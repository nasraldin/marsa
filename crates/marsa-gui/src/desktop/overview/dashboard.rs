//! Compose the operational view once. Layout policy changes grouping, spacing
//! and emphasis. Widgets are pure projections of one selected engine snapshot.
use super::*;
use crate::screens::workspace::{
    self,
    controls::{self, ActionIcon},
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
mod resources;
pub(super) use activity::Activity;

pub(super) struct Identity<'a> {
    pub name: SharedString,
    pub glyph: EnvironmentIcon,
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
    source: Option<Arc<BTreeMap<ContainerId, ContainerSummary>>>,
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
    pub(super) fn sync(&mut self, rows: Arc<BTreeMap<ContainerId, ContainerSummary>>) {
        if self.source.as_ref().is_some_and(|s| Arc::ptr_eq(s, &rows)) {
            return;
        }
        *self = Self::from_rows(rows.values());
        self.source = Some(rows);
    }
    pub(super) fn from_rows<'a>(rows: impl Iterator<Item = &'a ContainerSummary>) -> Self {
        let mut index = Self::default();
        for r in rows {
            let running = r.state == "running";
            let failed = bad_exit(&r.state, &r.status);
            let name = r
                .names
                .first()
                .map(|s| s.trim_start_matches('/'))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| r.id.as_str().get(..12).unwrap_or(r.id.as_str()));
            if index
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
                continue;
            }
            if failed {
                index.exits += 1;
            }
            if let Some(project) = r.compose_project() {
                let p = index.projects.entry(project.to_owned()).or_default();
                p.total += 1;
                p.running += usize::from(running);
                p.issues += usize::from(
                    failed || r.state == "restarting" || r.health() == Some("unhealthy"),
                );
            }
        }
        index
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
    Button::new(id)
        .ghost()
        .rounded(px(10.))
        .size(px(32.))
        .p_0()
        .tooltip(label)
        .accessibility_label(label)
        .child(svg().path(path).size(px(17.)).text_color(ink))
}
fn disclosure(
    s: &ScreenContext<'_>,
    id: &'static str,
    open: bool,
    show: TextKey,
    hide: TextKey,
) -> Button {
    let label = if open { hide } else { show }.text(s.locale);
    Button::new(id)
        .ghost()
        .rounded(px(10.))
        .h(px(32.))
        .px_2()
        .text_sm()
        .text_color(color(s.palette, C::TextMuted))
        .accessibility_label(label)
        .label(label)
        .child(if open {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        })
}

fn link(
    s: &ScreenContext<'_>,
    id: &'static str,
    route: Route,
    key: TextKey,
    cx: &Context<Desktop>,
) -> Button {
    let label = key.text(s.locale);
    Button::new(id)
        .ghost()
        .rounded(px(9.))
        .h(px(30.))
        .px_2()
        .label(label)
        .text_sm()
        .text_color(color(s.palette, C::AccentDefault))
        .on_click(cx.listener(move |d, _, _, cx| d.navigate(route, cx)))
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
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let ready = matches!(
            self.context_engine(cx),
            Some(EngineState::Ready | EngineState::Idle)
        );
        let wide = self.dashboard_width(window, cx) > 730.
            && self.display.ui_font_size == marsa_ui::preferences::UiFontSize::Default;
        let labels = |b: Button, k: TextKey| {
            b.accessibility_label(k.text(l))
                .tooltip(k.text(l))
                .when(wide, |b| b.label(k.text(l)))
                .when(!wide, |b| b.size(px(38.)).p_0())
        };
        row(l)
            .gap_2()
            .child(
                controls::tool(controls::with_icon(
                    Button::new("customize-dashboard"),
                    "icons/sliders-horizontal.svg",
                ))
                .accessibility_label(gui::GUI_DASHBOARD_CUSTOMIZE.text(l))
                .tooltip(gui::GUI_DASHBOARD_CUSTOMIZE.text(l))
                .when(wide, |b| b.label(gui::GUI_DASHBOARD_EDIT.text(l)))
                .when(!wide, |b| b.size(px(38.)).p_0())
                .on_click(cx.listener(|d, _, w, cx| d.edit_overview(w, cx))),
            )
            .when(ready, |bar| {
                bar.child(
                    labels(
                        controls::secondary(ActionIcon::Download.button("dashboard-pull")),
                        gui::GUI_DESKTOP_PULL_IMAGE,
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
                    labels(
                        controls::primary(ActionIcon::Add.button("dashboard-create")),
                        gui::GUI_DESKTOP_CREATE_CONTAINER,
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
        let split = width >= if large { 940. } else { 760. };
        let pad = if o.compact {
            10.
        } else if policy.dense_header {
            14.
        } else {
            16.
        };
        let mut body = column()
            .w_full()
            .flex_shrink_0()
            .gap(px(if o.compact { 12. } else { 20. }))
            .pb_4()
            .child(self.environment_strip(s, identity, cx))
            .children(self.attention(s, cx));
        if self.overview.stale {
            body = body.child(
                quiet(s)
                    .text_color(color(s.palette, C::StatusWarning))
                    .child(gui::GUI_DASHBOARD_STALE.text(l)),
            );
        }
        let mut visible = o
            .order
            .into_iter()
            .filter(|n| o.hidden & (1 << n) == 0 && (o.monitoring || matches!(n, 0 | 3)))
            .peekable();
        while let Some(n) = visible.next() {
            let pair = split
                && o.wide & (1 << n) == 0
                && visible.peek().is_some_and(|m| o.wide & (1 << m) == 0);
            let pane = |id: u8, cx: &Context<Self>| {
                let inner = match id {
                    0 => self.inventory(s, cx),
                    1 => self.workload(s, cx),
                    2 => self.consumers(s, cx),
                    3 => self.favorites(s, cx),
                    4 => self.activity(s, cx),
                    _ => self.storage(s, cx),
                };
                let tinted = if policy.status_chip {
                    id == 1 || (pair && id == 3)
                } else if policy.tint_projects {
                    id == 1 || id == 5
                } else if policy.summary {
                    id == 1 || id == 2
                } else {
                    id == 1
                };
                column()
                    .flex_1()
                    .when(tinted, |v| {
                        v.bg(color(s.palette, C::WorkspaceRail))
                            .rounded(px(16.))
                            .p(px(pad))
                    })
                    .when(!tinted && id != 0, |v| {
                        v.border_t_1()
                            .border_color(color(s.palette, C::WorkspaceRule))
                            .pt(px(pad))
                    })
                    .child(inner)
            };
            let mut line = row(l)
                .items_stretch()
                .gap(px(if o.compact { 16. } else { 24. }))
                .w_full()
                .flex_shrink_0()
                .child(pane(n, cx));
            if pair && let Some(m) = visible.next() {
                line = line.child(pane(m, cx));
            }
            body = body.child(line);
        }
        body
    }

    fn environment_strip(
        &self,
        s: &ScreenContext<'_>,
        identity: Identity<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let Identity {
            name,
            glyph,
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
        let vm = self.system.read(cx).runtime_sample();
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
        if let (Some(c), Some(m)) = (cpus.filter(|v| *v > 0), memory.filter(|v| *v > 0)) {
            details = details.child(
                row(l)
                    .gap_1()
                    .child(quiet(s).child(gui::GUI_DASHBOARD_RUNTIME.text(l)))
                    .child(
                        strong(s)
                            .text_sm()
                            .child(technical(&format!("{c} vCPU · {}", disk_bytes(l, m)))),
                    ),
            );
        }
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
        let info = column().flex_1().child(name_line);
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
            .child(
                div()
                    .size(px(if policy.dense_header { 40. } else { 46. }))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(14.))
                    .bg(color(s.palette, C::AccentSubtle))
                    .child(icon(s, environment_icon_path(glyph), C::AccentDefault).size(px(24.))),
            )
            .child(info)
            .child(toggle);
        column()
            .when(policy.status_chip || policy.tint_projects, |v| {
                v.bg(color(s.palette, C::WorkspaceRail))
                    .rounded(px(16.))
                    .px_4()
                    .py_3()
            })
            .when(!policy.status_chip && !policy.tint_projects, |v| {
                v.py_2()
                    .pb_4()
                    .border_b_1()
                    .border_color(color(s.palette, C::WorkspaceRule))
            })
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

    fn attention(&self, s: &ScreenContext<'_>, cx: &Context<Self>) -> Option<Div> {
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
        let vm = self.system.read(cx).runtime_sample();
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
                items.push(link(s, key.text(l), route, key, cx));
            }
        }
        if items.is_empty() {
            return None;
        }
        Some(
            row(l)
                .flex_wrap()
                .gap_2()
                .rounded(px(13.))
                .bg(color(s.palette, C::StatusWarningBg))
                .px_3()
                .py_1()
                .child(icon(s, "icons/triangle-alert.svg", C::StatusWarning))
                .child(heading(s, gui::GUI_DASHBOARD_ATTENTION.text(l)))
                .children(items.into_iter().map(|b| {
                    b.ghost()
                        .rounded(px(9.))
                        .text_sm()
                        .text_color(color(s.palette, C::StatusWarning))
                })),
        )
    }

    fn inventory(&self, s: &ScreenContext<'_>, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let Some(data) = self.overview.sample.as_ref() else {
            return column().child(quiet(s).child(gui::GUI_OVERVIEW_MEASURING.text(l)));
        };
        let expanded = self.overview.resources_open;
        let mut states = row(l).flex_wrap().gap_x_2().gap_y_1().child(
            Button::new("dashboard-containers")
                .ghost()
                .rounded(px(10.))
                .h(px(36.))
                .px_2()
                .child(
                    row(l)
                        .gap_2()
                        .child(icon(s, Route::Containers.icon(), C::AccentDefault))
                        .child(heading(s, Route::Containers.name(l)))
                        .child(strong(s).child(number(data.containers.as_ref().map(|c| c.total)))),
                )
                .accessibility_label(Route::Containers.name(l))
                .on_click(
                    cx.listener(|d, _, w, cx| d.open_container_filter(StatusFilter::All, w, cx)),
                ),
        );
        if let Some(c) = &data.containers {
            for (i, (f, n)) in [
                (StatusFilter::Running, c.running),
                (StatusFilter::Stopped, c.stopped),
                (StatusFilter::Paused, c.paused),
                (StatusFilter::Restarting, c.restarting),
                (StatusFilter::Healthy, c.healthy),
                (StatusFilter::Unhealthy, c.unhealthy),
                (StatusFilter::HealthStarting, c.health_starting),
                (StatusFilter::Other, c.other),
                (StatusFilter::Updates, c.updates),
            ]
            .into_iter()
            .enumerate()
            {
                // Warnings already have a dedicated action above the inventory.
                if (!expanded
                    && (n == 0 || matches!(f, StatusFilter::Restarting | StatusFilter::Unhealthy)))
                    || (expanded && i >= 6 && n == 0 && !(i == 8 && data.updates_checked))
                {
                    continue;
                }
                let (path, token) = f.icon();
                let ink = if n == 0 { C::TextMuted } else { token };
                states = states.child(
                    Button::new(("dash-filter", i))
                        .ghost()
                        .rounded(px(9.))
                        .h(px(32.))
                        .px_2()
                        .accessibility_label(format!("{} {n}", f.label(l)))
                        .child(
                            row(l)
                                .gap_2()
                                .child(icon(s, path, ink).size(px(15.)))
                                .child(quiet(s).text_sm().child(f.label(l)))
                                .child(strong(s).text_sm().child(n.to_string())),
                        )
                        .on_click(
                            cx.listener(move |d, _, w, cx| d.open_container_filter(f, w, cx)),
                        ),
                );
            }
        }
        let toggle = disclosure(
            s,
            "overview-resources",
            expanded,
            gui::GUI_DASHBOARD_RESOURCES,
            gui::GUI_DASHBOARD_HIDE_RESOURCES,
        )
        .on_click(cx.listener(|d, _, _, cx| {
            d.overview.resources_open = !d.overview.resources_open;
            cx.notify();
        }));
        let inventory = column().gap_2().child(
            row(l)
                .w_full()
                .justify_between()
                .flex_wrap()
                .gap_2()
                .child(states.min_w_0())
                .child(toggle),
        );
        if !expanded {
            return inventory;
        }
        let mut stats = row(l).w_full().flex_wrap().gap_2();
        for (i, (route, count)) in [
            (Route::Images, data.images),
            (Route::Volumes, data.volumes),
            (Route::Networks, data.networks),
            (Route::Compose, data.stacks),
        ]
        .into_iter()
        .enumerate()
        {
            stats = stats.child(
                Button::new(("dashboard-inventory", i))
                    .ghost()
                    .flex_1()
                    .min_w(px(140.))
                    .rounded(px(10.))
                    .h(px(36.))
                    .px_2()
                    .accessibility_label(route.name(l))
                    .child(
                        row(l)
                            .w_full()
                            .gap_2()
                            .child(icon(s, route.icon(), C::TextMuted))
                            .child(div().flex_1().text_sm().child(route.name(l)))
                            .child(strong(s).child(number(count))),
                    )
                    .on_click(cx.listener(move |d, _, _, cx| d.navigate(route, cx))),
            );
        }
        inventory.child(stats)
    }
}
