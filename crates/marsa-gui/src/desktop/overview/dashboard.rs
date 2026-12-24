//! Compose the operational view once. Layout policy changes grouping, spacing
//! and emphasis. Widgets are pure projections of one selected engine snapshot.
use super::*;
use crate::screens::workspace::{
    self,
    controls::{self, ActionIcon},
    layouts::OverviewFlow,
};
use ColorToken as C;
use marsa_ui::{
    TextKey,
    gpui::{
        FontWeight, InteractiveElement as _, SharedString, StatefulInteractiveElement as _,
        prelude::FluentBuilder as _,
    },
    tokens::typography::ui_size,
};
use std::hash::{Hash, Hasher};

mod activity;
mod inventory;
mod resources;
pub(super) use activity::Activity;
pub(super) use resources::{Coverage, PinChoices};

pub(super) struct Identity<'a> {
    pub name: SharedString,
    pub mark: &'static str,
    pub version: Option<&'a str>,
    pub platform: Option<String>,
    pub connection_type: Option<&'static str>,
    pub status_state: Option<EngineState>,
    pub status_label: &'static str,
    pub actions: Div,
    pub lima_feedback: Option<Div>,
}

#[derive(Default)]
pub(super) struct Index {
    source: std::sync::Weak<BTreeMap<ContainerId, ContainerSummary>>,
    counts: ContainerCounts,
    highlights: std::cell::RefCell<resources::Highlights>,
    projects: BTreeMap<String, Project>,
    containers: BTreeMap<ContainerId, (String, StatusFilter)>,
    exits: usize,
}
#[derive(Default)]
struct Project {
    running: usize,
    total: usize,
    issues: usize,
}

use crate::screens::containers::bad_exit;

impl Index {
    // AppState publishes immutable maps. A weak reference detects replacement
    // (including Arc::make_mut) without extending the inventory lifetime.
    pub(super) fn matches(&self, rows: &Arc<BTreeMap<ContainerId, ContainerSummary>>) -> bool {
        self.source.ptr_eq(&Arc::downgrade(rows))
    }

    pub(super) fn sync(
        &mut self,
        rows: &Arc<BTreeMap<ContainerId, ContainerSummary>>,
    ) -> ContainerCounts {
        if !self.matches(rows) {
            #[cfg(feature = "qualification")]
            if rows.len() >= 50_000 {
                println!("scan,counts,{}", rows.len());
            }
            let mut next = Self {
                source: Arc::downgrade(rows),
                ..Default::default()
            };
            next.counts = ContainerCounts::from_rows(rows.values().inspect(|row| {
                if PREVIEW {
                    next.add(row);
                }
            }));
            *self = next;
        }
        self.counts.clone()
    }

    pub(super) fn from_rows<'a>(rows: impl Iterator<Item = &'a ContainerSummary>) -> Self {
        let mut index = Self::default();
        for row in rows {
            index.add(row);
        }
        index
    }

    fn add(&mut self, r: &ContainerSummary) {
        let running = r.state == "running";
        let failed = bad_exit(&r.state, &r.status);
        let name = r
            .names
            .first()
            .map(|s| s.trim_start_matches('/'))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| r.id.as_str().get(..12).unwrap_or(r.id.as_str()));
        if self
            .containers
            .insert(
                r.id.clone(),
                (
                    name.to_owned(),
                    match r.state.as_str() {
                        "running" => StatusFilter::Running,
                        "paused" => StatusFilter::Paused,
                        "restarting" => StatusFilter::Restarting,
                        "created" | "exited" | "dead" => StatusFilter::Stopped,
                        _ => StatusFilter::Other,
                    },
                ),
            )
            .is_some()
        {
            return;
        }
        if failed {
            self.exits += 1;
        }
        if let Some(project) = r.compose_project() {
            let p = self.projects.entry(project.to_owned()).or_default();
            p.total += 1;
            p.running += usize::from(running);
            p.issues +=
                usize::from(failed || r.state == "restarting" || r.health() == Some("unhealthy"));
        }
    }
}

fn title(s: &ScreenContext<'_>, key: TextKey, path: &'static str) -> Div {
    row(s.locale)
        .gap_2()
        .min_w_0()
        .child(icon(s, path, C::TextMuted))
        .child(heading(s, key.text(s.locale)).text_size(ui_size(16.)))
}
fn column() -> Div {
    div().flex().flex_col().min_w_0().gap_2()
}
fn card(v: Div, s: &ScreenContext<'_>) -> Div {
    let card = v.bg(color(s.palette, C::Workspace)).rounded(px(16.));
    if s.palette.is_dark() {
        card.border_1()
            .border_color(color(s.palette, C::WorkspaceRule))
    } else {
        card.shadow_sm()
    }
}
fn strong(s: &ScreenContext<'_>) -> Div {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(s.palette, C::TextPrimary))
}
fn tool(
    id: impl Into<marsa_ui::gpui::ElementId>,
    label: &'static str,
    path: &'static str,
    ink: Hsla,
) -> Button {
    controls::icon_action(Button::new(id).ghost(), label)
        .child(svg().path(path).size(px(18.)).text_color(ink))
}

fn disclosure(
    s: &ScreenContext<'_>,
    id: &'static str,
    open: bool,
    show: TextKey,
    hide: TextKey,
) -> Button {
    tool(
        id,
        if open { hide } else { show }.text(s.locale),
        if open {
            "icons/chevron-up.svg"
        } else {
            "icons/chevron-down.svg"
        },
        color(s.palette, C::TextMuted),
    )
}

fn link(
    s: &ScreenContext<'_>,
    id: &'static str,
    route: Route,
    key: TextKey,
    cx: &Context<Desktop>,
) -> Button {
    let (icon, label) = if route == Route::Disk {
        (ActionIcon::Clean, key.text(s.locale).to_owned())
    } else {
        (
            ActionIcon::Next,
            format!("{} · {}", key.text(s.locale), route.name(s.locale)),
        )
    };
    controls::icon_action(icon.button(id).ghost(), label)
        .on_click(cx.listener(move |d, _, _, cx| d.navigate(route, cx)))
}

/// Only group adjacent flexible sections. Keep the user's explicit order and
/// widths authoritative, including a full-width chart or hidden list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Single(u8),
    Pair(u8, u8),
    ListsAndCharts,
    InventoryBand,
    ProjectShelf,
    ThreeColumns,
}

fn groups(
    o: marsa_ui::preferences::OverviewPreferences,
    flow: OverviewFlow,
    width: f32,
    large: bool,
) -> impl Iterator<Item = Group> {
    let split = width >= if large { 940. } else { 760. };
    let triple = !large && width >= 1120.;
    let mut order = o.order;
    let mut count = 0;
    for id in o.order {
        if o.hidden & (1 << id) == 0 && (o.monitoring || matches!(id, 0 | 3)) {
            order[count] = id;
            count += 1;
        }
    }
    let mut i = 0;
    std::iter::from_fn(move || {
        let remaining = &order[i..count];
        let flex = |n: u8| split && o.wide & (1 << n) == 0;
        let (group, step) = match remaining {
            [0, ..] if split && !large && flow == OverviewFlow::InventoryBand => {
                (Group::InventoryBand, 1)
            }
            // Keep the inventory together above a complete workload group.
            [0, 2, 3, 1, ..] | [0, 2, 1, ..] => (Group::Single(0), 1),
            [2, 3, 1, ..] if flex(2) && flex(3) && flex(1) => {
                let group = match flow {
                    OverviewFlow::ProjectShelf if !large => Group::ProjectShelf,
                    OverviewFlow::ThreeColumns if triple => Group::ThreeColumns,
                    _ => Group::ListsAndCharts,
                };
                (group, 3)
            }
            [a, b, ..] if flex(*a) && flex(*b) => (Group::Pair(*a, *b), 2),
            [a, ..] => (Group::Single(*a), 1),
            [] => return None,
        };
        i += step;
        Some(group)
    })
}

impl Desktop {
    fn dashboard_width(&self, window: &Window, cx: &App) -> f32 {
        let nav = if workspace::layouts::layout(self.options.design).horizontal {
            0.
        } else {
            crate::desktop::sidebar::preview_width(self, window, cx)
        };
        let docked = workspace::columns(cx).1;
        f32::from(window.viewport_size().width)
            - nav
            - 16.
            - 2. * workspace::density(cx).inset()
            - if docked { 368. } else { 0. }
    }
    pub(in crate::desktop) fn overview_actions(
        &self,
        s: &ScreenContext<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let ready = matches!(
            self.context_engine(cx),
            Some(EngineState::Ready | EngineState::Idle)
        );
        row(l)
            .gap_2()
            .child(
                controls::icon_action(
                    controls::with_icon(
                        Button::new("customize-dashboard"),
                        "icons/sliders-horizontal.svg",
                    )
                    .secondary(),
                    gui::GUI_DASHBOARD_CUSTOMIZE.text(l),
                )
                .on_click(cx.listener(|d, _, w, cx| d.edit_overview(w, cx))),
            )
            .when(ready, |bar| {
                bar.child(
                    controls::icon_action(
                        ActionIcon::Download.button("dashboard-pull").secondary(),
                        gui::GUI_DESKTOP_PULL_IMAGE.text(l),
                    )
                    .on_click(cx.listener(|d, _, w, cx| {
                        let Some(service) = d.services.clone() else {
                            return;
                        };
                        let source = d
                            .active_workspace(cx)
                            .map(crate::screens::resources::ResourceSource::from);
                        if source.is_none() && !d.environment.read(cx).includes_marsa() {
                            return;
                        }
                        d.navigate(Route::Images, cx);
                        d.resources.update(cx, |v, cx| {
                            v.open_pull(source, (d.locale, d.palette, d.display), service, w, cx)
                        });
                    })),
                )
                .child(
                    controls::icon_action(
                        ActionIcon::Add.button("dashboard-create").primary(),
                        gui::GUI_DESKTOP_CREATE_CONTAINER.text(l),
                    )
                    .on_click(cx.listener(|d, _, w, cx| {
                        d.navigate(Route::Containers, cx);
                        d.containers
                            .update(cx, |v, cx| v.create_from_overview(w, cx));
                    })),
                )
            })
    }

    pub(super) fn dashboard(
        &self,
        s: &ScreenContext<'_>,
        window: &Window,
        identity: Identity<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let o = self.options.overview;
        let policy = workspace::policy(cx);
        let width = self.dashboard_width(window, cx);
        let large = self.display.ui_font_size != marsa_ui::preferences::UiFontSize::Default;
        let pad = if o.compact {
            10.
        } else if policy.dense_header {
            14.
        } else {
            16.
        };
        // A short warning belongs with its engine. Keep a full row for
        // multiple problems, larger type or a narrow body.
        let (inline, below) = match self.attention(s, cx) {
            Some((n, issues)) if !large && n <= 2 && width >= 1_000. => (Some(issues), None),
            Some((_, issues)) => (None, Some(issues)),
            None => (None, None),
        };
        let mut body = column()
            .w_full()
            .flex_shrink_0()
            .gap(px(if o.compact { 12. } else { 20. }))
            .pb_4()
            .child(self.environment_strip(s, identity, inline, cx))
            .children(below);
        if self.overview.stale {
            body = body.child(
                quiet(s)
                    .text_color(color(s.palette, C::StatusWarning))
                    .child(gui::GUI_DASHBOARD_STALE.text(l)),
            );
        }
        let spacing = if o.compact { 12. } else { 16. };
        let gap = px(spacing);
        for group in groups(o, policy.overview, width, large) {
            let shelf = group == Group::ProjectShelf;
            let columns = match group {
                Group::Single(_) | Group::InventoryBand => 1.,
                Group::ThreeColumns => 3.,
                _ => 2.,
            };
            let content_width = (width + spacing) / columns - spacing - pad * 2.;
            let pane = |id: u8| {
                let inner = match id {
                    0 => self.inventory(s, group, large, cx),
                    1 => self.workload(s, group, cx),
                    2 => self.consumers(s, !large && content_width >= 400., cx),
                    3 => self.favorites(s, shelf, cx),
                    4 => self.activity(s, cx),
                    _ => self.storage(s, cx),
                };
                // Inventory has its own controls. Studio projects are already
                // individual cards. Every other peer shares the usage surface.
                if id == 0 || (shelf && id == 3) {
                    return inner;
                }
                let base = column()
                    .flex_shrink_0()
                    .p(px(pad))
                    .when(group == Group::ListsAndCharts && id == 3, |v| {
                        v.flex_grow(1.)
                    });
                let panel = if policy.raised_cards {
                    card(base, s)
                } else {
                    base.bg(color(s.palette, C::WorkspaceRail)).rounded(px(16.))
                };
                panel.child(inner)
            };
            let pair = || row(l).items_stretch().gap(gap).w_full().flex_shrink_0();
            body = body.child(match group {
                Group::Single(id) => pane(id).w_full(),
                Group::InventoryBand => pane(0).w_full(),
                Group::Pair(a, b) => pair().child(pane(a).flex_1()).child(pane(b).flex_1()),
                Group::ListsAndCharts => pair()
                    .child(column().flex_1().gap(gap).child(pane(2)).child(pane(3)))
                    .child(pane(1).flex_1()),
                Group::ProjectShelf => column()
                    .gap(gap)
                    .child(pair().child(pane(2).flex_1()).child(pane(1).flex_1()))
                    .child(pane(3)),
                Group::ThreeColumns => pair()
                    .child(pane(2).flex_1())
                    .child(pane(3).flex_1())
                    .child(pane(1).flex_1()),
            });
        }
        body
    }

    fn environment_strip(
        &self,
        s: &ScreenContext<'_>,
        identity: Identity<'_>,
        inline: Option<Div>,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let Identity {
            name,
            mark,
            version,
            platform,
            status_state,
            status_label,
            actions,
            lima_feedback,
            connection_type,
        } = identity;
        let policy = workspace::policy(cx);
        let expanded = self.overview.details_open;
        let mut details = row(l).flex_wrap().gap_x_4().gap_y_2();
        let capacity = self.overview.capacity.as_ref();
        let runtime = self
            .active_workspace(cx)
            .and_then(|w| w.lima_settings.as_ref());
        let managed = self.environment.read(cx).includes_marsa();
        let vm = self.system.read(cx).runtime_sample().filter(|_| managed);
        let cpus = capacity
            .and_then(|v| v.cpus)
            .or_else(|| runtime.map(|v| v.cpus))
            .or_else(|| {
                managed
                    .then(|| self.system.read(cx).configured_cpus())
                    .flatten()
            });
        let memory = capacity
            .and_then(|v| v.memory)
            .or_else(|| runtime.map(|v| v.memory_bytes))
            .or_else(|| vm.map(|v| v.memory_total_bytes));
        for text in [platform, connection_type.map(String::from)]
            .into_iter()
            .flatten()
        {
            details = details.child(quiet(s).text_sm().child(technical(&text)));
        }
        let runtime_capacity = match (cpus.filter(|v| *v > 0), memory.filter(|v| *v > 0)) {
            (Some(c), Some(m)) => Some(format!("{c} vCPU · {}", disk_bytes(l, m))),
            (Some(c), None) => Some(format!("{c} vCPU")),
            (None, Some(m)) => Some(disk_bytes(l, m)),
            _ => None,
        };
        if let Some((c, m)) = self.overview.host {
            details = details.child(
                row(l)
                    .gap_1()
                    .child(quiet(s).child(gui::GUI_DASHBOARD_HOST.text(l)))
                    .child(
                        strong(s)
                            .text_sm()
                            .child(technical(&format!("{c} CPU · {}", disk_bytes(l, m)))),
                    ),
            );
        }
        if let Some(vm) = vm.filter(|v| v.disk_total_bytes > 0) {
            details = details.child(quiet(s).child(format!(
                "{}  {} / {}",
                gui::GUI_OVERVIEW_DISK_USAGE.text(l),
                disk_bytes(l, vm.disk_used_bytes),
                disk_bytes(l, vm.disk_total_bytes)
            )));
        }
        if let Some(vm) = vm.filter(|v| v.memory_total_bytes > 0) {
            details = details.child(quiet(s).child(format!(
                "{}  {} / {}",
                gui::GUI_SYSTEM_MACHINE_MEMORY.text(l),
                disk_bytes(l, vm.memory_used_bytes),
                disk_bytes(l, vm.memory_total_bytes)
            )));
        }
        let status = if policy.status_chip {
            status::badge_with_text(l, s.palette, status_state, status_label)
        } else {
            status::inline_badge(l, s.palette, status_state, status_label)
        };
        let name_line = row(l)
            .gap_3()
            .flex_wrap()
            .child(
                strong(s)
                    .text_size(ui_size(21.))
                    .min_w_0()
                    .truncate()
                    .child(name),
            )
            .child(status)
            .children(
                version
                    .or_else(|| capacity.map(|e| e.version.as_str()))
                    .map(|v| quiet(s).text_sm().child(technical(&format!("Docker {v}")))),
            )
            .when(self.services.is_none(), |el| {
                el.child(quiet(s).child(gui::GUI_DASHBOARD_FIXTURE.text(l)))
            });
        let info = column()
            .flex_1()
            .gap_1()
            .child(name_line)
            .children(runtime_capacity.map(|value| {
                row(l)
                    .gap_2()
                    .flex_wrap()
                    .child(quiet(s).text_sm().child(gui::GUI_DASHBOARD_RUNTIME.text(l)))
                    .child(strong(s).text_sm().child(technical(&value)))
            }));
        let toggle = disclosure(
            s,
            "overview-details",
            expanded,
            gui::GUI_DASHBOARD_DETAILS,
            gui::GUI_DASHBOARD_HIDE_DETAILS,
        )
        .on_click(cx.listener(|d, _, _, cx| {
            d.overview.details_open = !d.overview.details_open;
            cx.notify();
        }));
        let line = row(l)
            .w_full()
            .gap_3()
            .when(!managed || !marsa_ui::is_brand_mark(mark), |line| {
                line.child(
                    div()
                        .size(px(if policy.dense_header { 40. } else { 46. }))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(14.))
                        .when(!marsa_ui::is_brand_mark(mark), |v| {
                            v.bg(color(s.palette, C::AccentSubtle))
                        })
                        .child(crate::screens::external_inventory::engine_mark(
                            mark,
                            if marsa_ui::is_brand_mark(mark) {
                                38.
                            } else {
                                24.
                            },
                            Some(color(s.palette, C::AccentDefault)),
                        )),
                )
            })
            .child(info)
            .children(inline)
            .child(toggle);
        column()
            .when(policy.status_chip || policy.tint_projects, |v| {
                v.bg(color(s.palette, C::WorkspaceRail))
                    .rounded(px(16.))
                    .px_4()
                    .py_3()
            })
            .when(!policy.status_chip && !policy.tint_projects, |v| v.py_2())
            .child(line)
            .when(expanded || !self.options.overview.monitoring, |v| {
                v.child(
                    row(l)
                        .gap_3()
                        .flex_wrap()
                        .border_t_1()
                        .border_color(color(s.palette, C::WorkspaceRule))
                        .pt_2()
                        .child(if expanded {
                            details
                                .flex_1()
                                .min_w_0()
                                .child(quiet(s).child(gui::GUI_DASHBOARD_UPTIME.text(l)))
                        } else {
                            quiet(s).flex_1().child(gui::GUI_DASHBOARD_PAUSED.text(l))
                        })
                        .child(actions),
                )
            })
            .children(lima_feedback)
    }

    fn attention(&self, s: &ScreenContext<'_>, cx: &Context<Self>) -> Option<(usize, Div)> {
        let l = s.locale;
        let mut items = Vec::new();
        let overview = &self.overview;
        if let Some(c) = overview.sample.as_ref().and_then(|d| d.containers.as_ref()) {
            for (f, n) in [
                (StatusFilter::Unhealthy, c.unhealthy),
                (StatusFilter::Restarting, c.restarting),
            ] {
                if n > 0 {
                    items.push(
                        Button::new(f.label(l))
                            .label(format!("{}  {n}", f.label(l)))
                            .on_click(
                                cx.listener(move |d, _, w, cx| d.open_container_filter(f, w, cx)),
                            ),
                    );
                }
            }
        }
        let index = &overview.index;
        if index.exits > 0 {
            items.push(
                Button::new("inspect-exit")
                    .label(format!(
                        "{}  {}",
                        gui::GUI_DASHBOARD_EXIT.text(l),
                        index.exits
                    ))
                    .on_click(cx.listener(|d, _, w, cx| {
                        d.open_container_filter(StatusFilter::FailedExit, w, cx)
                    })),
            );
        }
        let vm =
            self.system.read(cx).runtime_sample().filter(|_| {
                matches!(overview.target, Some(Target::Marsa(_))) && overview.plan.stats
            });
        let near_full = |used: u64, total: u64| total > 0 && used as f64 / total as f64 >= 0.90;
        let memory = overview.capacity.as_ref().and_then(|v| v.memory);
        let cpu_pressure = overview
            .sample
            .as_ref()
            .and_then(|v| v.utilization.as_ref())
            .and_then(OverviewUtilization::online_cpus)
            .zip(overview.usage_history.latest_engine(Metric::Cpu))
            .is_some_and(|(cores, total)| cores > 0 && total >= 90. * f64::from(cores));
        let pressure = cpu_pressure
            || vm.is_some_and(|v| near_full(v.memory_used_bytes, v.memory_total_bytes))
            || memory
                .zip(overview.usage_history.latest_engine(Metric::Memory))
                .is_some_and(|(total, used)| near_full(used as u64, total));
        let events = overview.events.as_ref();
        let problem = self.resources.read(cx).operation_failed()
            || self.containers.read(cx).operation_failed()
            || self.system.read(cx).operation_failed();
        for (show, key, route) in [
            (
                events.is_some_and(|e| e.repeated),
                gui::GUI_DASHBOARD_LOOP,
                Route::Activity,
            ),
            (
                problem || events.is_some_and(|e| e.failed),
                gui::GUI_DASHBOARD_FAILED,
                Route::Activity,
            ),
            (pressure, gui::GUI_DASHBOARD_PRESSURE, Route::Containers),
            (
                vm.is_some_and(|v| near_full(v.disk_used_bytes, v.disk_total_bytes)),
                gui::GUI_DASHBOARD_LOW,
                Route::Disk,
            ),
        ] {
            if show {
                items.push(
                    Button::new(key.text(l))
                        .label(key.text(l))
                        .on_click(cx.listener(move |d, _, _, cx| d.navigate(route, cx))),
                );
            }
        }
        if items.is_empty() {
            return None;
        }
        Some((
            items.len(),
            row(l)
                .flex_wrap()
                .gap_2()
                .rounded(px(controls::CORNER))
                .bg(color(s.palette, C::StatusWarningBg))
                .px_3()
                .py_1()
                .child(icon(s, "icons/triangle-alert.svg", C::StatusWarning))
                .child(heading(s, gui::GUI_DASHBOARD_ATTENTION.text(l)))
                .children(items.into_iter().map(|b| {
                    controls::tool(b)
                        .h(px(controls::ACTION))
                        .text_sm()
                        .text_color(color(s.palette, C::StatusWarning))
                })),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lagoon_places_inventory_above_workloads_and_shows_counts_at_launch() {
        let o = marsa_ui::preferences::OverviewPreferences::default();
        let view = Overview::default();
        let plan = groups(o, OverviewFlow::InventoryBand, 1294., false).collect::<Vec<_>>();
        assert_eq!(plan.len(), 2, "inventory needs its own row");
        assert_eq!(plan[1], Group::ListsAndCharts);
        assert!(!view.resources_collapsed);
    }

    #[test]
    fn workspaces_choose_distinct_groups_without_duplicating_sections() {
        use marsa_ui::preferences::{WorkspaceDesign as Id, WorkspacePreferences};
        let mut prefs = WorkspacePreferences::default();
        for (design, group) in [
            (Id::Lagoon, Group::InventoryBand),
            (Id::Studio, Group::ProjectShelf),
            (Id::Harbor, Group::ListsAndCharts),
            (Id::Tide, Group::ThreeColumns),
        ] {
            prefs.select(design);
            let flow = workspace::layouts::layout(design).resolve(&prefs).overview;
            let o = prefs.overview;
            let plan = |o, width, large| groups(o, flow, width, large).collect::<Vec<_>>();
            let inventory = if group == Group::InventoryBand {
                Group::InventoryBand
            } else {
                Group::Single(0)
            };
            let workload = if group == Group::InventoryBand {
                Group::ListsAndCharts
            } else {
                group
            };
            assert_eq!(plan(o, 1200., false), [inventory, workload]);
            let narrow = if group == Group::ProjectShelf {
                group
            } else {
                Group::ListsAndCharts
            };
            assert_eq!(plan(o, 800., false), [inventory, narrow]);
            assert_eq!(plan(o, 800., true), [0, 2, 3, 1].map(Group::Single));
            let mut wide = o;
            wide.wide = 1 << 1;
            assert_eq!(
                plan(wide, 1200., false),
                [inventory, Group::Pair(2, 3), Group::Single(1)]
            );
        }
    }

    #[test]
    fn dashboard_groups_follow_visibility_width_and_user_order() {
        let mut o = marsa_ui::preferences::OverviewPreferences::default();
        let rows = |o| groups(o, OverviewFlow::ListsBesideUsage, 1200., false).collect::<Vec<_>>();
        assert_eq!(rows(o), [Group::Single(0), Group::ListsAndCharts]);
        assert_eq!(
            groups(o, OverviewFlow::ListsBesideUsage, 640., false).collect::<Vec<_>>(),
            [0, 2, 3, 1].map(Group::Single)
        );
        o.hidden |= 1 << 3;
        assert_eq!(rows(o), [Group::Single(0), Group::Pair(2, 1)]);
        o.wide |= 1;
        o.order.swap(1, 3);
        assert_eq!(rows(o), [Group::Single(0), Group::Pair(1, 2)]);
        o.wide |= 1 << 1;
        assert_eq!(rows(o), [0, 1, 2].map(Group::Single));
        o.monitoring = false;
        assert_eq!(rows(o), [Group::Single(0)]);
    }
}
