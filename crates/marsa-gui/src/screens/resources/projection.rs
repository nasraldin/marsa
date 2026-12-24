//! Keep one projection for the active page. An immutable input can change
//! without changing its size, including on a same-engine refresh.

use super::{
    ExternalWorkspace, ResourceKind, ResourceRow, ResourcesView, ScreenContext, images, rows,
};
use crate::{
    screens::table::{SortMenuState, UsageFilter},
    store::{AppState, ComposeProject},
};
use marsa_client::docker::{
    ContainerId, ContainerSummary, ExternalEndpoint, ImageSummary, NetworkSummary, VolumeSummary,
};
use marsa_ui::{Locale, preferences::TimeFormat};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::Rc,
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

struct Identity<T>(Weak<T>);
impl<T> Identity<T> {
    fn of(source: &Arc<T>) -> Self {
        Self(Arc::downgrade(source))
    }
}
impl<T> PartialEq for Identity<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

#[derive(PartialEq)]
enum Collection {
    Images(Identity<BTreeMap<String, ImageSummary>>),
    Networks(Identity<BTreeMap<String, NetworkSummary>>),
    Volumes(Identity<BTreeMap<String, VolumeSummary>>),
    Compose(Identity<BTreeMap<String, ComposeProject>>),
}

#[derive(PartialEq)]
struct Local {
    containers: Identity<BTreeMap<ContainerId, ContainerSummary>>,
    resources: Collection,
}

impl Local {
    fn new(state: &AppState, kind: ResourceKind) -> Self {
        Self {
            containers: Identity::of(&state.containers()),
            resources: match kind {
                ResourceKind::Images => Collection::Images(Identity::of(&state.images())),
                ResourceKind::Networks => Collection::Networks(Identity::of(&state.networks())),
                ResourceKind::Volumes => Collection::Volumes(Identity::of(&state.volumes())),
                ResourceKind::Compose => {
                    Collection::Compose(Identity::of(&state.compose_projects()))
                }
            },
        }
    }
}

#[derive(PartialEq)]
struct Key {
    kind: ResourceKind,
    local: Option<Local>,
    external: Vec<Identity<ExternalWorkspace>>,
    locale: Locale,
    time_format: TimeFormat,
    filter: String,
    image_controls: Option<(UsageFilter, SortMenuState)>,
    selection: Option<(ResourceKind, String)>,
    endpoint: Option<ExternalEndpoint>,
}

#[derive(Clone)]
pub(super) struct Projection {
    pub(super) total: usize,
    pub(super) rows: Rc<Vec<ResourceRow>>,
    pub(super) detail: Option<Rc<ResourceRow>>,
}

#[derive(Default)]
pub(super) struct Cache(RefCell<Option<(Key, Instant, Projection)>>);

impl Cache {
    pub(super) fn clear(&self) {
        self.0.take();
    }

    fn get(&self, key: Key, build: impl FnOnce() -> Vec<ResourceRow>) -> Projection {
        if let Some((stored, time, projection)) = self.0.borrow().as_ref()
            && stored == &key
            && (key.kind != ResourceKind::Images || time.elapsed() < Duration::from_secs(60))
        {
            return projection.clone();
        }
        let mut rows = build();
        let total = rows.len();
        // Global search can open a detail hidden by the current page filter.
        let selected = key
            .selection
            .as_ref()
            .filter(|(page, _)| *page == key.kind)
            .and_then(|(_, id)| {
                rows.iter()
                    .position(|row| row.selected(id) && row.endpoint() == key.endpoint.as_ref())
            });
        let detail = if let Some(index) = selected {
            let detail = rows.swap_remove(index);
            rows = Vec::new();
            Some(Rc::new(detail))
        } else {
            if let Some((usage, sort)) = key.image_controls {
                images::filter_and_sort(&mut rows, &key.filter, usage, sort);
            } else if !key.filter.is_empty() {
                rows.retain(|row| row.matches(&key.filter));
            }
            None
        };
        let projection = Projection {
            total,
            rows: Rc::new(rows),
            detail,
        };
        self.0
            .replace(Some((key, Instant::now(), projection.clone())));
        projection
    }
}

impl ResourcesView {
    pub(super) fn project(
        &self,
        screen: &ScreenContext<'_>,
        kind: ResourceKind,
        local: bool,
        external: &[&Arc<ExternalWorkspace>],
        filter: &str,
    ) -> Projection {
        if kind == ResourceKind::Images && local && external.is_empty() && self.selection.is_none()
        {
            self.row_cache.clear();
            return Projection {
                total: screen.state.images().len(),
                rows: self.image_rows.local(screen, filter, &self.images),
                detail: None,
            };
        }
        self.image_rows.clear();
        let key = Key {
            kind,
            local: local.then(|| Local::new(screen.state, kind)),
            external: external.iter().map(|source| Identity::of(source)).collect(),
            locale: screen.locale,
            time_format: screen.display.time_format,
            filter: filter.into(),
            image_controls: (kind == ResourceKind::Images)
                .then_some((self.images.usage, self.images.sort)),
            selection: self.selection.clone(),
            endpoint: self.selected_endpoint.clone(),
        };
        self.row_cache.get(key, || {
            let mut resources = if local {
                rows::snapshot_rows(screen, kind, &self.volume_usage)
            } else {
                Vec::new()
            };
            let no_usage = BTreeMap::new();
            for external in external {
                let foreign = ScreenContext {
                    state: &external.state,
                    services: None,
                    ..*screen
                };
                let usage = self
                    .external_volume_usage
                    .iter()
                    .find(|(endpoint, _)| endpoint == &external.endpoint)
                    .map_or(&no_usage, |(_, usage)| usage);
                let source = super::ResourceSource::from(external.as_ref());
                resources.extend(
                    rows::snapshot_rows(&foreign, kind, usage)
                        .into_iter()
                        .map(|row| row.with_source(source.clone())),
                );
            }
            resources
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::ResourceSnapshot;
    use marsa_ui::Palette;

    fn state(driver: &str) -> AppState {
        let mut snapshot = ResourceSnapshot::default();
        for i in [2, 1] {
            snapshot.containers.push(serde_json::from_value(serde_json::json!({
                "Id":format!("{i:064x}"),"Names":[format!("/worker-{i}")],
                "Image":"test","ImageID":"image","Status":"Up","State":"running","Created":1,
                "Mounts":[
                    {"Type":"volume","Name":"cache","Destination":"/a"},
                    {"Type":"volume","Name":"cache","Destination":"/b"},
                    {"Type":"bind","Name":"other","Destination":"/c"}],
                "NetworkSettings":{"Networks":{"primary":{"NetworkID":"one"},"alias":{"NetworkID":"one"}}}
            })).unwrap());
        }
        for name in ["cache", "other"] {
            snapshot.volumes.push(VolumeSummary {
                name: name.into(),
                driver: driver.into(),
                scope: "local".into(),
                created_at: None,
            });
        }
        snapshot.networks.push(NetworkSummary {
            id: "one".into(),
            name: "demo".into(),
            driver: "bridge".into(),
            scope: "local".into(),
            internal: false,
        });
        AppState::index_resources(snapshot)
    }

    fn key(state: &AppState) -> Key {
        Key {
            kind: ResourceKind::Volumes,
            local: Some(Local::new(state, ResourceKind::Volumes)),
            external: vec![],
            locale: Locale::EnglishUs,
            time_format: TimeFormat::TwentyFourHour,
            filter: String::new(),
            image_controls: None,
            selection: None,
            endpoint: None,
        }
    }

    fn rows(state: &AppState, kind: ResourceKind) -> Vec<ResourceRow> {
        let screen = ScreenContext {
            locale: Locale::EnglishUs,
            palette: Palette::Light,
            display: Default::default(),
            state,
            services: None,
        };
        rows::snapshot_rows(&screen, kind, &BTreeMap::new())
    }

    #[test]
    fn resource_attachments_count_each_container_once_in_inventory_order() {
        let state = state("local");
        let volumes = rows(&state, ResourceKind::Volumes);
        assert_eq!(volumes[0].users, ["worker-1", "worker-2"]);
        assert!(volumes[1].users.is_empty());
        let networks = rows(&state, ResourceKind::Networks);
        assert_eq!(networks[0].users, volumes[0].users);
    }

    #[test]
    fn resource_rows_reuse_only_the_same_source_and_open_hidden_details() {
        let first = state("local");
        let other = state("different");
        let cache = Cache::default();
        let original = cache.get(key(&first), || rows(&first, ResourceKind::Volumes));
        let again = cache.get(key(&first), || panic!("unnecessary inventory scan"));
        assert!(Rc::ptr_eq(&original.rows, &again.rows));
        let changed = cache.get(key(&other), || rows(&other, ResourceKind::Volumes));
        assert_eq!(changed.rows[0].cells[1], "different");
        let mut filtered = key(&other);
        filtered.filter = "other".into();
        let result = cache.get(filtered, || rows(&other, ResourceKind::Volumes));
        assert_eq!((result.total, result.rows.len()), (2, 1));
        assert_eq!(result.rows[0].key(), "other");
        let mut selected = key(&other);
        selected.filter = "other".into();
        selected.selection = Some((ResourceKind::Volumes, "cache".into()));
        let detail = cache
            .get(selected, || rows(&other, ResourceKind::Volumes))
            .detail
            .unwrap();
        assert_eq!(detail.key(), "cache");
        cache.clear();
        assert_eq!(Rc::strong_count(&detail), 1);
    }
}
