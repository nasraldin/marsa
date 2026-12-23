//! Capture state and subscribe at one cursor under the same lock as publishers.

use std::{
    collections::VecDeque,
    io,
    path::PathBuf,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard},
    time::{Instant as BindInstant, SystemTime},
};

use futures_util::{Stream, stream};
use marsa_core::settings::{NetworkMode, Settings, VmBackend};
use marsa_proto::guest::v1::EgressStage;
use marsa_proto::host::v1::{
    DaemonEvent, DaemonSnapshot, EngineHealthState, EngineStatus, HostEvent, HostEventKind,
    ListForwardedPortsResponse, ListPendingApprovalsResponse, NetworkMode as WireMode,
    NetworkStatus, PendingApproval, SettingsChanged, SettingsSnapshot, SubscribeRequest,
    VmStatsSample, daemon_event::Body, events_server::Events,
};
use marsa_vm::NetworkSpec;
use tokio::{
    sync::{broadcast, oneshot, watch},
    time::Instant,
};
use tonic::{Request, Response, Status};

use crate::supervisor::{AlternateFailure, BootNetwork, NetworkResult, State, Transition};

use super::{
    TypedApi,
    agents::queue::{Outcome, Queue},
    bind_prompts, diagnostics, engine,
};

const CAPACITY: usize = 128;
pub(super) type Output<T> = Pin<Box<dyn Stream<Item = Result<T, Status>> + Send>>;

#[derive(Clone)]
pub(super) struct Bus(Arc<Mutex<StateAtCursor>>);

struct StateAtCursor {
    stream_id: String,
    sequence: u64,
    engine: EngineStatus,
    network: Option<NetworkStatus>,
    ports: ListForwardedPortsResponse,
    startup: Settings,
    trust_restart_pending: bool,
    system_proxy_pending: bool,
    idle_restart_pending: bool,
    bind_prompts: bind_prompts::Pending,
    once_staged: Vec<PathBuf>,
    once_active: Vec<PathBuf>,
    mounted_binds: Option<Arc<marsa_share::Allowlist>>,
    settings: Settings,
    settings_snapshot: SettingsSnapshot,
    stats: Option<VmStatsSample>,
    engine_history: VecDeque<diagnostics::EngineSample>,
    approvals: Queue,
    events: broadcast::Sender<DaemonEvent>,
    settings_events: broadcast::Sender<SettingsSnapshot>,
    inventory_changes: watch::Sender<()>,
    stats_events: broadcast::Sender<VmStatsSample>,
    #[cfg(target_os = "macos")]
    menu_bar: watch::Sender<super::menu_bar::MenuBarState>,
}

impl Bus {
    pub(super) fn host(&self, kind: HostEventKind) {
        self.lock()
            .publish(Body::Host(HostEvent { kind: kind.into() }));
    }

    pub(super) fn new(settings: Settings) -> io::Result<Self> {
        let mut stream_id = [0; 16];
        getrandom::fill(&mut stream_id).map_err(io::Error::other)?;
        let mut initial_revision = [0; 8];
        initial_revision.copy_from_slice(&stream_id[..8]);
        let initial_revision = (u64::from_be_bytes(initial_revision) >> 1) + 1;
        let initial_toml = settings.to_toml().map_err(io::Error::other)?;
        #[cfg(target_os = "macos")]
        let menu_bar = watch::channel(super::menu_bar::MenuBarState {
            engine: engine::wire_state(State::Stopped),
            language: settings.ui.language,
            pending_approvals: 0,
        })
        .0;
        Ok(Self(Arc::new(Mutex::new(StateAtCursor {
            stream_id: stream_id.iter().map(|byte| format!("{byte:02x}")).collect(),
            sequence: 0,
            engine: EngineStatus {
                state: engine::wire_state(State::Stopped).into(),
                backend: backend_name(settings.vm.backend).into(),
                ..Default::default()
            },
            network: None,
            ports: ListForwardedPortsResponse::default(),
            startup: settings.clone(),
            trust_restart_pending: false,
            system_proxy_pending: false,
            idle_restart_pending: false,
            bind_prompts: bind_prompts::Pending::default(),
            once_staged: Vec::new(),
            once_active: Vec::new(),
            mounted_binds: None,
            settings,
            settings_snapshot: SettingsSnapshot {
                settings_toml: initial_toml,
                revision: initial_revision,
                restart_required: false,
            },
            stats: None,
            engine_history: VecDeque::new(),
            approvals: Queue::default(),
            events: broadcast::channel(CAPACITY).0,
            settings_events: broadcast::channel(8).0,
            inventory_changes: watch::channel(()).0,
            stats_events: broadcast::channel(CAPACITY).0,
            #[cfg(target_os = "macos")]
            menu_bar,
        }))))
    }

    pub(super) fn inventory_changes(&self) -> watch::Receiver<()> {
        self.lock().inventory_changes.subscribe()
    }

    pub(super) fn invalidate_docker_inventory(&self) {
        let mut state = self.lock();
        if state.binds_are_live() {
            state.inventory_changes.send_replace(());
            state.publish(Body::DockerInventoryChanged(Default::default()));
        }
    }

    pub(super) fn backend(&self, name: &str) {
        self.lock().engine.backend = name.into();
    }

    pub(super) fn configured_network_mode(&self) -> NetworkMode {
        self.lock().settings.network.mode
    }

    pub(super) fn forwarded_ports(&self) -> ListForwardedPortsResponse {
        self.lock().ports.clone()
    }

    pub(super) fn ports(&self, ports: ListForwardedPortsResponse) {
        let mut state = self.lock();
        if state.ports != ports {
            state.ports = ports.clone();
            state.publish(Body::ForwardedPorts(ports));
        }
    }

    pub(super) fn engine_status(&self) -> EngineStatus {
        self.lock().engine.clone()
    }

    pub(super) fn engine(&self, transition: &Transition) {
        let mut state = self.lock();
        if transition.previous != transition.current {
            // A cold activation retires any engine that cached the previous roots.
            // A CA change staged during this new boot must survive runtime_applied.
            if transition.current == State::Starting {
                state.trust_restart_pending = false;
            }
            let health = match transition.current {
                State::Stopped | State::Starting | State::Stopping | State::Failed => {
                    state.stats = None;
                    EngineHealthState::Unspecified.into()
                }
                _ => state.engine.guest_health,
            };
            if matches!(
                transition.current,
                State::Stopped | State::Stopping | State::Failed
            ) {
                state.once_active.clear();
                state.mounted_binds = None;
            }
            state.engine = engine::from_transition(&state.engine.backend, transition, health);
            let status = state.engine.clone();
            state.publish(Body::Engine(status));
        }

        let previous = state.network.take();
        let configured = state.startup.network.mode;
        let current = transition
            .network
            .map(|network| network_status(configured, network));
        if current != previous {
            let status = current.clone().unwrap_or_else(|| NetworkStatus {
                configured_mode: mode(configured).into(),
                ..Default::default()
            });
            state.publish(Body::Network(status));
        }
        state.network = current;
    }

    pub(super) fn health(&self, health: EngineHealthState) {
        let mut state = self.lock();
        if state.accepts_guest() && state.engine.guest_health() != health {
            state.engine.guest_health = health.into();
            let status = state.engine.clone();
            state.publish(Body::Engine(status));
        }
    }

    pub(super) fn stats(&self, sample: VmStatsSample) {
        let mut state = self.lock();
        if state.accepts_guest() {
            state.stats = Some(sample);
            let _ = state.stats_events.send(sample);
        }
    }

    pub(super) fn disk_sample(&self) -> Option<VmStatsSample> {
        let state = self.lock();
        matches!(
            state.engine.state(),
            marsa_proto::host::v1::EngineState::Ready | marsa_proto::host::v1::EngineState::Idle
        )
        .then_some(state.stats)
        .flatten()
    }

    pub(super) fn settings(&self) -> (Settings, SettingsSnapshot) {
        let state = self.lock();
        (state.settings.clone(), state.settings_snapshot.clone())
    }

    pub(super) fn permits_registry_observations(&self) -> bool {
        self.lock()
            .settings
            .ui
            .environment_monitoring
            .get("marsa")
            .is_some_and(|settings| {
                settings.check_image_updates && settings.check_managed_registry_updates
            })
    }

    pub(super) fn boot_configuration(&self) -> (Settings, Vec<PathBuf>) {
        let state = self.lock();
        (state.settings.clone(), state.once_staged.clone())
    }

    pub(super) fn stage_once(&self, paths: Vec<PathBuf>) {
        let mut state = self.lock();
        for path in paths {
            if !state.once_staged.contains(&path) && !state.settings.shares.contains(&path) {
                state.once_staged.push(path);
            }
        }
    }

    pub(super) fn reset_bind_approvals(&self) {
        let mut state = self.lock();
        state.once_staged.clear();
        state.once_active.clear();
        state.mounted_binds = None;
        state.bind_prompts = bind_prompts::Pending::default();
        state.publish(Body::BindApprovals(Default::default()));
    }

    pub(super) fn activate_binds(&self, mounted: Arc<marsa_share::Allowlist>, paths: &[PathBuf]) {
        let mut state = self.lock();
        state.mounted_binds = Some(mounted);
        state.once_active = paths.to_vec();
        state.once_staged.retain(|staged| !paths.contains(staged));
    }

    pub(super) fn bind_configuration(&self) -> Option<super::bind_policy::Mounted> {
        let state = self.lock();
        if !state.binds_are_live() {
            return None;
        }
        let mut approved = state.settings.shares.clone();
        approved.extend(state.once_active.iter().cloned());
        Some(super::bind_policy::Mounted {
            allowlist: state.mounted_binds.clone()?,
            approved,
            language: state.settings.ui.language,
            revision: state.settings_snapshot.revision,
        })
    }

    pub(super) fn bindings_current(&self, mounted: &super::bind_policy::Mounted) -> bool {
        self.lock().matches_binding(mounted)
    }

    pub(super) fn bind_prompt(
        &self,
        mounted: &super::bind_policy::Mounted,
        paths: Arc<marsa_share::Allowlist>,
    ) -> io::Result<Option<String>> {
        let mut state = self.lock();
        if !state.matches_binding(mounted) {
            return Ok(None);
        }
        let current = BindInstant::now();
        let id = state.bind_prompts.enqueue(paths, current, now())?;
        if id.is_some() {
            let approvals = state.bind_prompts.list(current);
            state.publish(Body::BindApprovals(approvals));
        }
        Ok(id)
    }

    pub(super) fn expire_bind_prompt(&self, id: &str) {
        let mut state = self.lock();
        let current = BindInstant::now();
        if state.bind_prompts.expire(id, current) {
            let approvals = state.bind_prompts.list(current);
            state.publish(Body::BindApprovals(approvals));
        }
    }

    pub(super) fn pending_bind(&self, id: &str) -> Option<Arc<marsa_share::Allowlist>> {
        self.lock().bind_prompts.get(id, BindInstant::now())
    }

    pub(super) fn finish_bind_prompt(&self, id: &str, denied: bool) {
        let mut state = self.lock();
        let current = BindInstant::now();
        state.bind_prompts.finish(id, denied);
        let remaining = state.bind_prompts.list(current);
        state.publish(Body::BindApprovals(remaining));
    }

    pub(super) fn trust_restart_pending(&self) -> bool {
        self.lock().trust_restart_pending
    }

    pub(super) fn settings_snapshot(&self) -> SettingsSnapshot {
        self.lock().settings_snapshot.clone()
    }

    pub(super) fn update_settings(
        &self,
        settings: Settings,
        text: String,
        revision: u64,
        idle_applied: bool,
    ) -> SettingsSnapshot {
        let mut state = self.lock();
        state.idle_restart_pending = !idle_applied;
        if settings.network.proxy != state.settings.network.proxy {
            state.system_proxy_pending = false;
        }
        let restart_required = state.system_proxy_pending
            || state.trust_restart_pending
            || !idle_applied
            || restart_changed(&state.startup, &settings);
        state.settings = settings;
        let snapshot = SettingsSnapshot {
            settings_toml: text,
            revision,
            restart_required,
        };
        state.settings_snapshot = snapshot.clone();
        state.publish(Body::Settings(SettingsChanged { revision }));
        let _ = state.settings_events.send(snapshot.clone());
        snapshot
    }

    pub(super) fn startup_settings(&self) -> Settings {
        self.lock().startup.clone()
    }

    pub(super) fn system_proxy_pending(&self, pending: bool) {
        let mut state = self.lock();
        if state.system_proxy_pending == pending {
            return;
        }
        state.system_proxy_pending = pending;
        let required = pending
            || state.trust_restart_pending
            || state.idle_restart_pending
            || restart_changed(&state.startup, &state.settings);
        if required != state.settings_snapshot.restart_required {
            state.settings_snapshot.restart_required = required;
            let snapshot = state.settings_snapshot.clone();
            state.publish(Body::Settings(SettingsChanged {
                revision: snapshot.revision,
            }));
            let _ = state.settings_events.send(snapshot);
        }
    }

    pub(super) fn trust_staged(&self) {
        let mut state = self.lock();
        state.trust_restart_pending = true;
        if !state.settings_snapshot.restart_required {
            state.settings_snapshot.restart_required = true;
            let snapshot = state.settings_snapshot.clone();
            state.publish(Body::Settings(SettingsChanged {
                revision: snapshot.revision,
            }));
            let _ = state.settings_events.send(snapshot);
        }
    }

    pub(super) fn runtime_applied(&self, applied: &Settings) {
        let mut state = self.lock();
        state.startup = applied.clone();
        state.idle_restart_pending = false;
        let required = state.system_proxy_pending
            || state.trust_restart_pending
            || restart_changed(applied, &state.settings);
        if state.settings_snapshot.restart_required != required {
            state.settings_snapshot.restart_required = required;
            let snapshot = state.settings_snapshot.clone();
            state.publish(Body::Settings(SettingsChanged {
                revision: snapshot.revision,
            }));
            let _ = state.settings_events.send(snapshot);
        }
    }

    pub(super) fn diagnostic_snapshot(&self) -> diagnostics::Snapshot {
        let state = self.lock();
        diagnostics::Snapshot::new(
            &state.settings,
            &state.engine,
            &state.engine_history,
            state.network.as_ref(),
            state.settings_snapshot.restart_required,
        )
    }

    pub(super) fn watch_settings(&self, stop: watch::Receiver<bool>) -> Output<SettingsSnapshot> {
        let state = self.lock();
        stream_from(
            Some(state.settings_snapshot.clone()),
            state.settings_events.subscribe(),
            stop,
        )
    }

    pub(super) fn watch_stats(&self, stop: watch::Receiver<bool>) -> Output<VmStatsSample> {
        let state = self.lock();
        stream_from(state.stats, state.stats_events.subscribe(), stop)
    }

    #[cfg(target_os = "macos")]
    pub(super) fn watch_menu_bar(&self) -> watch::Receiver<super::menu_bar::MenuBarState> {
        self.lock().menu_bar.subscribe()
    }

    pub(super) fn pending_approvals(&self) -> ListPendingApprovalsResponse {
        self.lock().approvals.list(Instant::now())
    }

    pub(super) fn request_approval(
        &self,
        details: PendingApproval,
        expires: Instant,
    ) -> Result<(String, oneshot::Receiver<Outcome>), Status> {
        let mut state = self.lock();
        let now = Instant::now();
        let pending = state.approvals.add(details, expires, now)?;
        state.publish_approvals(now);
        Ok(pending)
    }

    pub(super) fn discard_approval(&self, id: &str) {
        let mut state = self.lock();
        if state.approvals.remove(id) {
            state.publish_approvals(Instant::now());
        }
    }

    pub(super) fn resolve_approval(&self, id: &str, choice: Outcome) -> Result<(), Status> {
        let mut state = self.lock();
        let now = Instant::now();
        state.approvals.resolve(id, choice, now)?;
        state.publish_approvals(now);
        Ok(())
    }

    pub(super) fn publish_grants(&self, grants: marsa_proto::host::v1::ListGrantsResponse) {
        self.lock().publish(Body::Grants(grants));
    }

    fn subscribe(&self, stop: watch::Receiver<bool>) -> Output<DaemonEvent> {
        let state = self.lock();
        let first = state.envelope(Body::Snapshot(DaemonSnapshot {
            engine: Some(state.engine.clone()),
            settings_revision: state.settings_snapshot.revision,
            approvals: Some(state.approvals.list(Instant::now())),
            bind_approvals: Some(state.bind_prompts.list(BindInstant::now())),
            network: state.network.clone(),
            forwarded_ports: Some(state.ports.clone()),
            ..Default::default()
        }));
        stream_from(Some(first), state.events.subscribe(), stop)
    }

    fn lock(&self) -> MutexGuard<'_, StateAtCursor> {
        self.0.lock().unwrap_or_else(|lock| lock.into_inner())
    }
}

impl StateAtCursor {
    fn binds_are_live(&self) -> bool {
        use marsa_proto::host::v1::EngineState;
        matches!(self.engine.state(), EngineState::Ready | EngineState::Idle)
    }

    fn matches_binding(&self, mounted: &super::bind_policy::Mounted) -> bool {
        self.binds_are_live()
            && self.settings_snapshot.revision == mounted.revision
            && self
                .mounted_binds
                .as_ref()
                .is_some_and(|active| Arc::ptr_eq(active, &mounted.allowlist))
    }

    fn accepts_guest(&self) -> bool {
        use marsa_proto::host::v1::EngineState as Wire;
        matches!(
            self.engine.state(),
            Wire::Starting | Wire::Booting | Wire::Ready | Wire::Idle
        )
    }

    fn publish_approvals(&mut self, now: Instant) {
        self.publish(Body::Approvals(self.approvals.list(now)));
    }

    fn publish(&mut self, body: Body) {
        #[cfg(target_os = "macos")]
        self.menu_bar
            .send_if_modified(|state| state.apply(&body, self.settings.ui.language));
        self.sequence += 1;
        let event = self.envelope(body);
        if let Some(Body::Engine(status)) = &event.body {
            if self.engine_history.len() == CAPACITY {
                self.engine_history.pop_front();
            }
            self.engine_history
                .push_back(diagnostics::EngineSample::new(
                    status,
                    event.sequence,
                    event.observed_at_unix_millis,
                ));
        }
        let _ = self.events.send(event);
    }

    fn envelope(&self, body: Body) -> DaemonEvent {
        DaemonEvent {
            stream_id: self.stream_id.clone(),
            sequence: self.sequence,
            observed_at_unix_millis: now(),
            body: Some(body),
        }
    }
}

fn stream_from<T: Clone + Send + 'static>(
    first: Option<T>,
    receiver: broadcast::Receiver<T>,
    stop: watch::Receiver<bool>,
) -> Output<T> {
    Box::pin(stream::unfold(
        (first, receiver, stop, false),
        |(first, mut receiver, mut stop, failed)| async move {
            if failed || *stop.borrow() {
                return None;
            }
            let item = match first {
                Some(first) => Ok(first),
                None => tokio::select! {
                    biased;
                    _ = stop.wait_for(|closing| *closing) => return None,
                    item = receiver.recv() => match item {
                        Ok(event) => Ok(event),
                        Err(broadcast::error::RecvError::Closed) => return None,
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            Err(Status::resource_exhausted("stream fell behind; reconnect for a new snapshot"))
                        }
                    },
                },
            };
            let failed = item.is_err();
            Some((item, (None, receiver, stop, failed)))
        },
    ))
}

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default()
}

pub(super) fn backend_name(backend: VmBackend) -> &'static str {
    match backend {
        VmBackend::Vz => "vz",
        VmBackend::Krun => "krun",
    }
}

#[tonic::async_trait]
impl Events for TypedApi {
    type SubscribeStream = Output<DaemonEvent>;

    async fn subscribe(
        &self,
        request: Request<SubscribeRequest>,
    ) -> Result<Response<Self::SubscribeStream>, Status> {
        self.authorize(request)?;
        let _admission = self.inner.factory_reset.read()?;
        Ok(Response::new(
            self.inner.events.subscribe(self.inner.closing.subscribe()),
        ))
    }
}

fn restart_changed(applied: &Settings, desired: &Settings) -> bool {
    applied.vm.cpus != desired.vm.cpus
        || applied.vm.backend != desired.vm.backend
        || applied.vm.memory != desired.vm.memory
        || applied.disk.data_size_limit != desired.disk.data_size_limit
        || applied.disk.exclude_from_backup != desired.disk.exclude_from_backup
        || applied.shares != desired.shares
        || applied.network.mode != desired.network.mode
        || applied.network.registry_mirrors != desired.network.registry_mirrors
        || applied.network.insecure_registries != desired.network.insecure_registries
        || applied.network.dns != desired.network.dns
        || applied.network.proxy != desired.network.proxy
}

pub(super) fn mode(value: NetworkMode) -> WireMode {
    match value {
        NetworkMode::Auto => WireMode::Auto,
        NetworkMode::Nat => WireMode::Nat,
        NetworkMode::Userspace => WireMode::Userspace,
    }
}

pub(super) fn network_status(configured: NetworkMode, network: BootNetwork) -> NetworkStatus {
    let active = match network.active {
        NetworkSpec::Nat => WireMode::Nat,
        NetworkSpec::Userspace => WireMode::Userspace,
    };
    let reason = match network.result {
        NetworkResult::Unchecked | NetworkResult::NativeHealthy => None,
        NetworkResult::PinnedHealthy => Some(match network.active {
            NetworkSpec::Nat => "native_healthy".into(),
            NetworkSpec::Userspace => "userspace_healthy".into(),
        }),
        NetworkResult::Unavailable => Some("probe_unavailable".into()),
        NetworkResult::Fallback(stage) => {
            Some(format!("native_{}_userspace_verified", stage_name(stage)))
        }
        NetworkResult::NativeDegraded(stage) => Some(format!("native_{}", stage_name(stage))),
        NetworkResult::AlternateFailed { native, alternate } => {
            let alternate = match alternate {
                AlternateFailure::Boot(stage) => engine::stage_name(stage),
                AlternateFailure::Egress(stage) => stage_name(stage),
                AlternateFailure::Transport => "transport_unavailable",
                AlternateFailure::Inconclusive => "probe_unavailable",
            };
            Some(format!(
                "native_{}_alternate_{alternate}",
                stage_name(native)
            ))
        }
        NetworkResult::RestartForUserspace(stage) => Some(format!(
            "native_{}_userspace_restart_pending",
            stage_name(stage)
        )),
        NetworkResult::UserspaceDegraded(stage) => Some(format!("userspace_{}", stage_name(stage))),
        NetworkResult::TransportUnavailable => Some("transport_unavailable".into()),
    };
    NetworkStatus {
        configured_mode: mode(configured).into(),
        active_mode: active.into(),
        restart_pending: network.result.restart_pending(configured).then_some(true),
        reason,
        ..Default::default()
    }
}

fn stage_name(stage: EgressStage) -> &'static str {
    match stage {
        EgressStage::Unspecified => "unknown",
        EgressStage::Healthy => "healthy",
        EgressStage::Dns => "dns",
        EgressStage::Route => "route",
        EgressStage::Tcp => "tcp",
        EgressStage::Tls => "tls",
        EgressStage::Http => "http",
        EgressStage::Policy => "policy",
    }
}

#[cfg(test)]
mod tests {
    use futures_util::StreamExt;

    use super::*;

    #[test]
    fn successful_activation_clears_restart_only_for_the_configuration_it_loaded() {
        let original = Settings::default();
        let bus = Bus::new(original.clone()).unwrap();
        let mut desired = original.clone();
        desired.vm.memory = Some(1024 * 1024 * 1024);
        let revision = bus.settings_snapshot().revision + 1;
        assert!(
            bus.update_settings(desired.clone(), desired.to_toml().unwrap(), revision, true)
                .restart_required
        );

        bus.runtime_applied(&original);
        assert!(bus.settings_snapshot().restart_required);

        bus.runtime_applied(&desired);
        let applied = bus.settings_snapshot();
        assert_eq!(applied.revision, revision);
        assert!(!applied.restart_required);
    }

    #[test]
    fn trust_staged_during_a_new_activation_survives_settings_reconciliation() {
        let settings = Settings::default();
        let bus = Bus::new(settings.clone()).unwrap();
        let start = Transition {
            previous: State::Stopped,
            current: State::Starting,
            failure: None,
            network: None,
        };
        bus.engine(&start);
        bus.trust_staged();
        bus.runtime_applied(&settings);
        assert!(bus.settings_snapshot().restart_required);
        bus.engine(&start);
        bus.runtime_applied(&settings);
        assert!(!bus.settings_snapshot().restart_required);
    }

    #[tokio::test]
    async fn paused_subscriber_never_receives_a_gap_as_if_it_were_contiguous() {
        let bus = Bus::new(Settings::default()).unwrap();
        let (_closing, stop) = watch::channel(false);
        let mut stream = bus.subscribe(stop.clone());

        for _ in 0..=CAPACITY {
            bus.engine(&Transition {
                previous: State::Starting,
                current: State::Booting,
                failure: None,
                network: None,
            });
        }

        let first = stream.next().await.unwrap().unwrap();
        assert_eq!(first.sequence, 0);
        assert!(matches!(first.body, Some(Body::Snapshot(_))));
        assert_eq!(
            stream.next().await.unwrap().unwrap_err().code(),
            tonic::Code::ResourceExhausted
        );
        assert!(stream.next().await.is_none());

        let latest = bus.subscribe(stop).next().await.unwrap().unwrap();
        assert_eq!(latest.sequence, CAPACITY as u64 + 1);
        assert_eq!(latest.stream_id, first.stream_id);
    }
}
