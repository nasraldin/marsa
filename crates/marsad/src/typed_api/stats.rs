//! Stream bounded observations from the active guest control session.

use std::{io, time::Duration};

use marsa_proto::{
    guest::v1::VmStats,
    host::{
        DOCKER_INVENTORY_LIMIT, docker_activity_query,
        docker_registry::{DistributionInspect, REGISTRY_DIGEST_TIMEOUT, registry_digest_path},
        v1::{
            DockerOverviewRequest, DockerOverviewResponse, DockerOverviewSection,
            DockerRegistryDigestRequest, DockerRegistryDigestResponse, VmStatsRequest,
            VmStatsSample, stats_server::Stats,
        },
    },
};
use tokio::{
    sync::{Semaphore, watch},
    time::timeout,
};
use tonic::{Request, Response, Status};

use crate::guest_control::docker_http;

use super::{
    TypedApi,
    events::{self, Output},
    inventory_cache::{self, InventoryCache},
    inventory_events::ready,
};

// No queue of invalidations. Reconcile after quiet periods even if Docker
// missed an event, and leave time for foreground requests after each burst.
const MIN_REFRESH: Duration = Duration::from_secs(5);
const RECONCILE: Duration = Duration::from_secs(60);

async fn wait_for_refresh(changes: &mut watch::Receiver<()>, first: bool) -> bool {
    let start = tokio::time::Instant::now();
    if !first && matches!(timeout(RECONCILE, changes.changed()).await, Ok(Err(_))) {
        return false;
    }
    tokio::time::sleep_until(start + MIN_REFRESH).await;
    changes.borrow_and_update();
    true
}

fn background_sections(version_loaded: bool) -> impl Iterator<Item = DockerOverviewSection> {
    InventoryCache::cacheable_sections()
        .iter()
        .copied()
        .filter(move |section| {
            *section != DockerOverviewSection::Disk
                && (!version_loaded || *section != DockerOverviewSection::Version)
        })
}

pub(super) struct OverviewReads {
    collections: Vec<Semaphore>,
    samples: Semaphore,
}

impl OverviewReads {
    pub(super) fn new() -> Self {
        Self {
            collections: InventoryCache::cacheable_sections()
                .iter()
                .map(|_| Semaphore::new(1))
                .collect(),
            samples: Semaphore::new(16),
        }
    }
    fn budget(&self, section: DockerOverviewSection) -> &Semaphore {
        InventoryCache::cacheable_sections()
            .iter()
            .position(|s| *s == section)
            .map_or(&self.samples, |index| &self.collections[index])
    }
}

impl TypedApi {
    /// Publish the latest stats received from the active, validated guest session.
    pub fn publish_guest_stats(&self, stats: VmStats) {
        publish(&self.inner.events, stats);
    }

    /// Subscribe only while the engine is active. A stop cancels a slow sweep.
    pub(crate) fn spawn_inventory_refresh(&self) {
        let Some(supervisor) = &self.supervisor else {
            return;
        };
        let mut snapshots = supervisor.snapshots();
        let api = self.clone();
        let mut closing = api.inner.closing.subscribe();
        tokio::spawn(async move {
            if *closing.borrow_and_update() {
                return;
            }
            tokio::select! {
                _ = closing.changed() => {},
                () = async {
                    while snapshots.wait_for(ready).await.is_ok() {
                        tokio::select! {
                            stopped = snapshots.wait_for(|snapshot| !ready(snapshot)) => {
                                if stopped.is_err() { return; }
                            },
                            () = api.refresh_running() => return,
                        }
                    }
                } => {}
            }
        });
    }

    async fn refresh_running(&self) {
        let mut changes = self.inner.events.inventory_changes();
        let mut first = true;
        let mut version_loaded = false;
        loop {
            if !wait_for_refresh(&mut changes, first).await {
                return;
            }
            first = false;
            for section in background_sections(version_loaded) {
                let Ok(_permit) = self.inner.overview_reads.budget(section).try_acquire() else {
                    continue;
                };
                match self.refresh_overview_section(section).await {
                    Ok(()) => version_loaded |= section == DockerOverviewSection::Version,
                    Err(error) => {
                        tracing::debug!(?section, %error, "inventory cache refresh skipped")
                    }
                }
            }
        }
    }

    async fn refresh_overview_section(&self, section: DockerOverviewSection) -> Result<(), Status> {
        let path = overview_path(DockerOverviewRequest {
            section: section.into(),
            ..Default::default()
        })
        .map_err(Status::invalid_argument)?;
        let _access = self.inner.factory_reset.read()?;
        self.read_live(section, &path).await?;
        Ok(())
    }

    async fn fetch_overview(
        &self,
        request: DockerOverviewRequest,
        prefer_cache: bool,
    ) -> Result<DockerOverviewResponse, Status> {
        let _access = self.inner.factory_reset.read()?;
        let section = request.section();
        let path = overview_path(request).map_err(Status::invalid_argument)?;
        if prefer_cache
            && InventoryCache::is_cacheable(section)
            && let Ok(Some(cached)) = self.inner.inventory.get(section)
        {
            return Ok(DockerOverviewResponse {
                json: cached.json.clone(),
                observed_at_unix_millis: cached.observed_at_unix_millis,
            });
        }

        // Overview follows its disk snapshot probe with a live request. Never
        // run a potentially 40-second scan inside the two-second cache probe.
        if prefer_cache && section == DockerOverviewSection::Disk {
            return Err(Status::not_found("no cached Docker disk usage"));
        }
        let budget = self.inner.overview_reads.budget(section);
        let _permit = timeout(Duration::from_secs(1), budget.acquire())
            .await
            .map_err(|_| Status::resource_exhausted("Docker overview is busy"))?
            .map_err(|_| Status::unavailable("Docker overview closed"))?;
        let (json, observed_at_unix_millis) = self.read_live(section, &path).await?;
        Ok(DockerOverviewResponse {
            json: json.to_vec(),
            observed_at_unix_millis,
        })
    }

    async fn read_live(
        &self,
        section: DockerOverviewSection,
        path: &str,
    ) -> Result<(hyper::body::Bytes, i64), Status> {
        let deadline = match section {
            DockerOverviewSection::Disk => Duration::from_secs(40),
            _ => Duration::from_secs(10),
        };
        let maximum = match section {
            DockerOverviewSection::Containers
            | DockerOverviewSection::Images
            | DockerOverviewSection::Volumes
            | DockerOverviewSection::Networks => DOCKER_INVENTORY_LIMIT,
            _ => inventory_cache::CACHE_SECTION_LIMIT,
        };
        let not_running = || Status::failed_precondition("Docker overview requires a running VM");
        let supervisor = self.supervisor.as_ref().ok_or_else(not_running)?;
        let json = timeout(deadline, async {
            let stream = supervisor.connect_running_docker().await?;
            docker_http::get(stream, path, maximum).await
        })
        .await
        .map_err(|_| Status::deadline_exceeded("Docker overview timed out"))?
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotConnected => not_running(),
            _ => Status::unavailable("could not read Docker overview"),
        })?;
        let observed_at_unix_millis = inventory_cache::now_millis();
        if InventoryCache::is_cacheable(section)
            && let Err(error) = self
                .inner
                .inventory
                .record(section, json.clone(), observed_at_unix_millis)
                .await
        {
            tracing::warn!(%error, ?section, "failed to store overview section");
        }
        Ok((json, observed_at_unix_millis))
    }
}

pub(super) fn publish(bus: &events::Bus, stats: VmStats) {
    if stats.memory_used_bytes > stats.memory_total_bytes
        || stats.data_disk_used_bytes > stats.data_disk_total_bytes
    {
        return;
    }
    bus.stats(VmStatsSample {
        observed_at_unix_millis: events::now(),
        cpu_busy_nanos: stats.cpu_busy_nanos,
        memory_used_bytes: stats.memory_used_bytes,
        memory_total_bytes: stats.memory_total_bytes,
        disk_used_bytes: stats.data_disk_used_bytes,
        disk_total_bytes: stats.data_disk_total_bytes,
        network_rx_bytes: stats.network_rx_bytes,
        network_tx_bytes: stats.network_tx_bytes,
    });
}

#[tonic::async_trait]
impl Stats for TypedApi {
    type VmStatsStream = Output<VmStatsSample>;

    async fn vm_stats(
        &self,
        request: Request<VmStatsRequest>,
    ) -> Result<Response<Self::VmStatsStream>, Status> {
        self.authorize(request)?;
        Ok(Response::new(
            self.inner
                .events
                .watch_stats(self.inner.closing.subscribe()),
        ))
    }

    async fn docker_overview(
        &self,
        request: Request<DockerOverviewRequest>,
    ) -> Result<Response<DockerOverviewResponse>, Status> {
        let request = self.authorize(request)?;
        let prefer_cache = request.prefer_cache;
        Ok(Response::new(
            self.fetch_overview(request, prefer_cache).await?,
        ))
    }

    async fn docker_registry_digest(
        &self,
        request: Request<DockerRegistryDigestRequest>,
    ) -> Result<Response<DockerRegistryDigestResponse>, Status> {
        let request = self.authorize(request)?;
        self.inner.factory_reset.read()?;
        let path = registry_digest_path(&request.reference)
            .ok_or_else(|| Status::invalid_argument("invalid tagged Docker image reference"))?;
        let declined = || Status::permission_denied("built-in registry checks are disabled");
        if !self.inner.events.permits_registry_observations() {
            return Err(declined());
        }
        let _permit = self
            .inner
            .registry_observations
            .try_acquire()
            .map_err(|_| Status::resource_exhausted("too many pending built-in registry checks"))?;
        let not_running = || Status::failed_precondition("registry checks require a running VM");
        let supervisor = self.supervisor.as_ref().ok_or_else(not_running)?;
        let json = timeout(REGISTRY_DIGEST_TIMEOUT, async {
            let stream = supervisor.connect_running_docker().await?;
            docker_http::get(stream, &format!("/v1.57{path}"), 64 * 1024).await
        })
        .await
        .map_err(|_| Status::deadline_exceeded("built-in registry lookup timed out"))?
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotConnected => not_running(),
            _ => Status::unavailable("could not read registry image digest"),
        })?;
        if !self.inner.events.permits_registry_observations() {
            return Err(declined());
        }
        let digest = serde_json::from_slice::<DistributionInspect>(&json)
            .ok()
            .and_then(DistributionInspect::into_digest)
            .ok_or_else(|| Status::data_loss("invalid registry image digest"))?;
        Ok(Response::new(DockerRegistryDigestResponse { digest }))
    }
}

fn overview_path(request: DockerOverviewRequest) -> Result<String, &'static str> {
    let section = request.section();
    if request.activity_hours.is_some() && section != DockerOverviewSection::Activity {
        return Err("Docker activity hours require the activity section");
    }
    let id = &request.container_id;
    if section == DockerOverviewSection::ContainerStats {
        if id.len() != 64
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err("invalid Docker container identifier");
        }
        return Ok(format!("/v1.57/containers/{id}/stats?stream=false"));
    }
    if !id.is_empty() {
        return Err("unexpected Docker container identifier");
    }
    if section == DockerOverviewSection::Activity {
        let path = docker_activity_query(
            inventory_cache::now_millis() / 1000,
            request.activity_hours.unwrap_or(24),
        )
        .ok_or("invalid Docker activity hours")?;
        return Ok(format!("/v1.57{path}"));
    }
    Ok(match section {
        DockerOverviewSection::Containers => "/v1.57/containers/json?all=true",
        DockerOverviewSection::Images => "/v1.57/images/json?all=true",
        DockerOverviewSection::Volumes => "/v1.57/volumes",
        DockerOverviewSection::Networks => "/v1.57/networks",
        DockerOverviewSection::Disk => "/v1.57/system/df?verbose=true",
        DockerOverviewSection::Version => "/v1.57/version",
        _ => return Err("invalid Docker overview section"),
    }
    .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn quiet_refresh_and_event_bursts_are_bounded() {
        let (tx, mut rx) = watch::channel(());
        let start = tokio::time::Instant::now();
        assert!(wait_for_refresh(&mut rx, true).await);
        assert_eq!(start.elapsed(), MIN_REFRESH);
        for _ in 0..1000 {
            tx.send_replace(());
        }
        assert!(wait_for_refresh(&mut rx, false).await);
        assert_eq!(start.elapsed(), MIN_REFRESH * 2);
        assert!(wait_for_refresh(&mut rx, false).await);
        assert_eq!(start.elapsed(), MIN_REFRESH * 2 + RECONCILE);
        drop(tx);
        assert!(!wait_for_refresh(&mut rx, false).await);
    }

    #[tokio::test(start_paused = true)]
    async fn quiet_five_minutes_exclude_disk_and_repeat_only_collections() {
        use DockerOverviewSection::*;
        let (_tx, mut rx) = watch::channel(());
        let start = tokio::time::Instant::now();
        let mut requests = Vec::new();
        for round in 0..=5 {
            assert!(wait_for_refresh(&mut rx, round == 0).await);
            if start.elapsed() >= Duration::from_secs(300) {
                break;
            }
            requests.extend(background_sections(round != 0));
        }
        assert_eq!(requests.len(), 21);
        assert!(!requests.contains(&Disk));
        assert_eq!(requests.iter().filter(|s| **s == Version).count(), 1);
    }

    #[tokio::test]
    async fn cold_disk_probe_does_not_attempt_a_live_scan() {
        let home = tempfile::tempdir().unwrap();
        let paths = marsa_core::paths::MarsaPaths::from_root(home.path()).unwrap();
        let api =
            TypedApi::new(paths, nix::unistd::geteuid().as_raw(), Default::default()).unwrap();
        let request = DockerOverviewRequest {
            section: DockerOverviewSection::Disk.into(),
            prefer_cache: true,
            ..Default::default()
        };
        let error = api.fetch_overview(request.clone(), true).await.unwrap_err();
        assert_eq!(error.code(), tonic::Code::NotFound);
        let error = api.fetch_overview(request, false).await.unwrap_err();
        assert_eq!(error.code(), tonic::Code::FailedPrecondition);
    }

    #[test]
    fn independent_read_budgets_limit_sampling_and_duplicate_scans() {
        use DockerOverviewSection::*;
        let reads = OverviewReads::new();
        let disk = reads.budget(Disk).try_acquire().unwrap();
        assert!(reads.budget(Disk).try_acquire().is_err());
        let samples: Vec<_> = (0..16)
            .map(|_| reads.budget(ContainerStats).try_acquire().unwrap())
            .collect();
        assert!(reads.budget(Activity).try_acquire().is_err());
        assert!(reads.budget(Containers).try_acquire().is_ok());
        drop((disk, samples));
        assert!(reads.budget(Disk).try_acquire().is_ok());
    }

    #[test]
    fn overview_routes_accept_only_fixed_queries_and_full_container_ids() {
        let make = |section: DockerOverviewSection, id: &str| DockerOverviewRequest {
            section: section.into(),
            container_id: id.into(),
            prefer_cache: false,
            activity_hours: None,
        };
        assert_eq!(
            overview_path(make(DockerOverviewSection::Disk, "")).unwrap(),
            "/v1.57/system/df?verbose=true"
        );
        let id = "1a".repeat(32);
        assert_eq!(
            overview_path(make(DockerOverviewSection::ContainerStats, &id)).unwrap(),
            format!("/v1.57/containers/{id}/stats?stream=false")
        );
        assert!(overview_path(make(DockerOverviewSection::ContainerStats, "../json")).is_err());
        assert!(overview_path(make(DockerOverviewSection::Containers, &id)).is_err());
        assert!(overview_path(make(DockerOverviewSection::Unspecified, "")).is_err());
        let mut history = make(DockerOverviewSection::Activity, "");
        history.activity_hours = Some(6);
        let route = overview_path(history.clone()).unwrap();
        let (since, until) = route
            .strip_prefix("/v1.57/events?since=")
            .unwrap()
            .split_once("&until=")
            .unwrap();
        assert_eq!(
            until.parse::<i64>().unwrap() - since.parse::<i64>().unwrap(),
            21_600
        );
        history.activity_hours = Some(0);
        assert!(overview_path(history.clone()).is_err());
        history.section = DockerOverviewSection::Containers.into();
        history.activity_hours = Some(24);
        assert!(overview_path(history).is_err());
    }
}
