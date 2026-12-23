//! Compose the operational view once. Layout policy changes grouping, spacing
//! and emphasis. Widgets are pure projections of one selected engine snapshot.
use super::*;
use crate::screens::workspace::{
    self,
    controls::{self, ActionIcon},
};
use ColorToken as C;
use marsa_ui::direction::LogicalStyle as _;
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
    fn dashboard_width(&self, window: &Window) -> f32 {
        let horizontal = workspace::layouts::layout(self.options.design).horizontal;
        let nav = if horizontal {
            0.
        } else if self.collapsed {
            90.
        } else {
            245.
        };
        f32::from(window.viewport_size().width)
            - nav
            - 70.
            - if self.editor.is_some() { 368. } else { 0. }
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
        let wide = self.dashboard_width(window) > 730.;
        let labels = |b: Button, k: TextKey| {
            b.accessibility_label(k.text(l))
                .tooltip(k.text(l))
                .when(wide, |b| b.label(k.text(l)))
                .when(!wide, |b| b.size(px(38.)).p_0())
        };
        row(l)
            .gap_2()
            .child(
                tool(
                    "customize-dashboard",
                    gui::GUI_DASHBOARD_CUSTOMIZE.text(l),
                    "icons/sliders-horizontal.svg",
                    color(s.palette, C::TextMuted),
                )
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
        let width = self.dashboard_width(window);
        let split = width > if policy.dense_header { 790. } else { 850. };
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
            .gap(px(pad))
            .padding_end(px(18.), cx)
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
        if !o.monitoring {
            body = body.child(quiet(s).child(gui::GUI_DASHBOARD_PAUSED.text(l)));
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
                    id == 1 || id == 3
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
                .gap(px(if policy.status_chip { 24. } else { pad }))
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
        let mut details = row(l).flex_wrap().gap_x_3().gap_y_1();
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
        for text in [
            version
                .or_else(|| capacity.map(|e| e.version.as_str()))
                .map(|v| format!("Docker {v}")),
            platform,
            connection_type.map(String::from),
        ]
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
            .child(
                div()
                    .id("overview-clock")
                    .tooltip(move |w, cx| {
                        marsa_ui::gpui_component::tooltip::Tooltip::new(
                            gui::GUI_DASHBOARD_UPTIME.text(l),
                        )
                        .build(w, cx)
                    })
                    .child(icon(s, "icons/clock.svg", C::TextMuted).size(px(14.))),
            )
            .when(self.services.is_none(), |el| {
                el.child(quiet(s).child(gui::GUI_DASHBOARD_FIXTURE.text(l)))
            });
        let info = column().flex_1().gap_1().child(name_line).child(details);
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
            .child(actions);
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
        let policy = workspace::policy(cx);
        let o = self.options.overview;
        let mut stats = row(l).w_full().flex_wrap().gap_2();
        for (i, (route, count)) in [
            (Route::Containers, data.containers.as_ref().map(|c| c.total)),
            (Route::Images, data.images),
            (Route::Volumes, data.volumes),
            (Route::Networks, data.networks),
            (Route::Compose, data.stacks),
        ]
        .into_iter()
        .enumerate()
        {
            let token = match i {
                1 => C::DiskImages,
                2 => C::DiskVolumes,
                3 => C::ChartMemory,
                4 => C::StatusRunning,
                _ => C::AccentDefault,
            };
            stats = stats.child(
                Button::new(("dashboard-inventory", i))
                    .ghost()
                    .flex_1()
                    .min_w(px(138.))
                    .rounded(px(12.))
                    .h(px(if o.compact { 36. } else { 44. }))
                    .px_2()
                    .when(policy.summary, |v| v.bg(color(s.palette, C::WorkspaceRail)))
                    .accessibility_label(route.name(l))
                    .child(
                        row(l)
                            .w_full()
                            .gap_2()
                            .child(icon(s, route.icon(), token))
                            .child(div().flex_1().text_sm().child(route.name(l)))
                            .child(strong(s).text_size(ui_size(18.)).child(number(count))),
                    )
                    .on_click(cx.listener(move |d, _, w, cx| {
                        if route == Route::Containers {
                            d.open_container_filter(StatusFilter::All, w, cx)
                        } else {
                            d.navigate(route, cx)
                        }
                    })),
            );
        }
        let mut states = row(l).flex_wrap().gap_x_2().gap_y_1();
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
                if i >= 6 && n == 0 && !(i == 8 && data.updates_checked) {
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
        column().gap_1().child(stats).child(states)
    }
}
