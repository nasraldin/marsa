//! A window-local, read-only view of the selected Docker engine's retained activity.
//! Keep the list bounded by the client, and build only the visible rows.
use super::*;
use crate::screens::{common::technical, external_inventory::engine_mark, workspace::controls};
use ColorToken as C;
use marsa_client::docker::DockerActivity;
use marsa_ui::{
    direction::{LogicalStyle as _, POPOVER_TOP_END},
    gpui::{Div, FontWeight, SharedString, UniformListScrollHandle, svg, uniform_list},
    gpui_component::{Selectable as _, popover::Popover},
    tokens::typography::ui_size,
};
use std::rc::Rc;

pub(super) fn action_label(action: &str, l: Locale) -> SharedString {
    let key = match action {
        "start" => gui::GUI_DASHBOARD_START,
        "stop" => gui::GUI_DASHBOARD_STOP,
        "die" => gui::GUI_DASHBOARD_DIE,
        "restart" => gui::GUI_DASHBOARD_RESTART,
        "pull" => gui::GUI_DASHBOARD_PULL,
        "build" => gui::GUI_DASHBOARD_BUILD,
        "create" => gui::GUI_DASHBOARD_CREATE,
        "destroy" => gui::GUI_DASHBOARD_DESTROY,
        "pause" => gui::GUI_DASHBOARD_PAUSE,
        "unpause" => gui::GUI_DASHBOARD_UNPAUSE,
        "health_status" => gui::GUI_DASHBOARD_HEALTH,
        "exec" => gui::GUI_DASHBOARD_EXEC,
        "failed" | "fail" | "error" => gui::GUI_DASHBOARD_FAILED,
        "exec_create" => gui::GUI_NOTICES_COMMAND_CREATED,
        "exec_start" => gui::GUI_NOTICES_COMMAND_STARTED,
        "exec_die" => gui::GUI_NOTICES_COMMAND_EXITED,
        "oom" => gui::GUI_NOTICES_OOM,
        "connect" => gui::GUI_NOTICES_CONNECT,
        "disconnect" => gui::GUI_NOTICES_DISCONNECT,
        "unhealthy" => gui::GUI_OVERVIEW_UNHEALTHY,
        _ => return technical(action),
    };
    key.text(l).into()
}

pub(super) fn warning(action: &str) -> bool {
    matches!(action, "unhealthy" | "oom" | "fail" | "failed" | "error")
}

#[derive(Clone, PartialEq)]
struct Entry {
    kind: String,
    action: String,
    subject: String,
    timestamp: i64,
}

impl Entry {
    fn warning(&self) -> bool {
        warning(&self.action)
    }
    fn row(
        &self,
        l: Locale,
        p: Palette,
        format: marsa_ui::preferences::TimeFormat,
        grouped: Option<usize>,
    ) -> Div {
        let muted = color(p, C::TextMuted);
        let route = self.resource();
        let kind = self.kind_label(l);
        let warning = self.warning();
        let ink = color(
            p,
            if warning {
                C::StatusWarning
            } else {
                C::TextPrimary
            },
        );
        let time = if self.timestamp > 0 {
            marsa_ui::locale_format::time_utc(l, format, self.timestamp.saturating_mul(1000))
        } else {
            "—".into()
        };
        let name = if self.subject.is_empty() {
            kind.clone()
        } else {
            technical(&self.subject)
        };
        row(l)
            .gap_3()
            .w_full()
            .h(ui_size(62.))
            .px_2()
            .child(
                svg()
                    .path(if warning {
                        "icons/triangle-alert.svg"
                    } else {
                        route.unwrap_or(Route::Activity).icon()
                    })
                    .size(px(18.))
                    .flex_shrink_0()
                    .text_color(if warning { ink } else { muted }),
            )
            .child(
                align(div().flex().flex_col().min_w_0().flex_1().gap_1(), l)
                    .child(
                        row(l)
                            .w_full()
                            .gap_2()
                            .child(
                                align(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(ui_size(14.)),
                                    l,
                                )
                                .child(name),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(ui_size(12.))
                                    .text_color(muted)
                                    .child(technical(&time)),
                            ),
                    )
                    .child(
                        row(l)
                            .gap_2()
                            .text_size(ui_size(13.))
                            .text_color(muted)
                            .child(div().truncate().text_color(ink).child(
                                if let Some(n) = grouped {
                                    SharedString::from(format!(
                                        "{}  {n}",
                                        gui::GUI_DASHBOARD_EXEC.text(l)
                                    ))
                                } else {
                                    action_label(&self.action, l)
                                },
                            ))
                            .when(grouped.is_none() && !self.subject.is_empty(), |r| {
                                r.child(div().size(px(3.)).rounded_full().bg(muted))
                                    .child(div().truncate().child(kind))
                            }),
                    ),
            )
    }
    fn kind_label(&self, l: Locale) -> SharedString {
        match self.kind.as_str() {
            "container" => gui::GUI_ENVIRONMENT_ICON_BOX,
            "image" => gui::GUI_DESKTOP_IMAGE,
            "volume" => gui::GUI_SYSTEM_ACTIVITY_VOLUME,
            "network" => gui::GUI_ENVIRONMENT_TAB_NETWORK,
            "daemon" => gui::GUI_OVERVIEW_ENGINE_TYPE,
            _ => return technical(&self.kind),
        }
        .text(l)
        .into()
    }
    fn resource(&self) -> Option<Route> {
        Some(match self.kind.as_str() {
            "container" => Route::Containers,
            "image" => Route::Images,
            "network" => Route::Networks,
            "volume" => Route::Volumes,
            "daemon" => Route::Machine,
            _ => return None,
        })
    }
}

impl From<DockerActivity> for Entry {
    fn from(event: DockerActivity) -> Self {
        Self {
            action: if event.is_unhealthy() {
                "unhealthy".into()
            } else {
                event.action
            },
            kind: event.kind,
            subject: event.subject,
            timestamp: event.timestamp,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    #[default]
    All,
    Warnings,
    Containers,
}

// A busy health probe can fill the entire Docker history with exec_create,
// exec_start and exec_die. Retain the original index and timestamp of the
// newest event for each subject. Never infer a number of commands from these.
fn command_groups(events: &[Entry]) -> Rc<[(usize, usize)]> {
    if events.len() < 8
        || !events.iter().all(|e| {
            e.kind == "container"
                && !e.subject.is_empty()
                && matches!(e.action.as_str(), "exec_create" | "exec_start" | "exec_die")
        })
    {
        return Rc::from([]);
    }
    let mut by_subject = std::collections::BTreeMap::new();
    let mut groups = Vec::new();
    for (index, event) in events.iter().enumerate() {
        let count = by_subject.entry(event.subject.as_str()).or_insert_with(|| {
            groups.push((index, 0));
            groups.len() - 1
        });
        groups[*count].1 += 1;
    }
    if groups.len() == events.len() {
        return Rc::from([]);
    }
    groups.into()
}

#[derive(Default)]
pub(super) struct Notifications {
    pub(super) open: bool,
    pub(super) filter: Filter,
    groups: Rc<[(usize, usize)]>,
    events: Option<Rc<[Entry]>>,
    issues: Rc<[usize]>,
    scroll: UniformListScrollHandle,
    pub(super) failed: bool,
    pub(super) pending: bool,
    pub(super) unseen: bool,
}

impl Notifications {
    pub(super) fn publish(&mut self, events: Vec<DockerActivity>) -> bool {
        let next: Rc<[Entry]> = events.into_iter().map(Entry::from).collect();
        if self.events.as_deref() == Some(next.as_ref()) {
            return false;
        }
        self.replace(next);
        true
    }
    fn replace(&mut self, events: Rc<[Entry]>) {
        self.issues = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.warning().then_some(i))
            .collect();
        self.groups = command_groups(&events);
        if self.events.is_none() && !self.groups.is_empty() {
            self.filter = Filter::Containers;
        } else if self.filter == Filter::Containers && self.groups.is_empty() {
            self.filter = Filter::All;
            self.scroll = UniformListScrollHandle::new();
        }
        self.events = Some(events);
    }
    pub(super) fn reset_feed(&mut self) {
        *self = Self {
            open: self.open,
            ..Default::default()
        };
    }
    fn set_open(&mut self, open: bool) {
        self.open = open;

        self.scroll = UniformListScrollHandle::new();
        if open {
            self.unseen = false;
        } else {
            self.reset_feed();
        }
    }
}

impl Desktop {
    pub(super) fn bell(&self, trigger: Button, window: &Window, cx: &Context<Self>) -> Popover {
        let title = gui::GUI_SETTINGS_NOTIFICATIONS.text(self.locale);
        let feed = &self.notifications;
        let label = if feed.unseen {
            format!("{title} · {}", gui::GUI_NOTICES_NEW.text(self.locale))
        } else {
            title.to_owned()
        };
        let trigger = controls::icon_action(trigger, label)
            .track_focus(&self.bell_focus)
            .when(feed.open, |b| b.bg(color(self.palette, C::Workspace)))
            .child(
                row(self.locale)
                    .relative()
                    .size(px(22.))
                    .justify_center()
                    .child(
                        svg()
                            .path("icons/bell.svg")
                            .size(px(21.))
                            .text_color(color(self.palette, C::TextPrimary)),
                    )
                    .children(feed.unseen.then(|| {
                        div()
                            .absolute()
                            .top_0()
                            .inset_end(px(0.), cx)
                            .size(px(8.))
                            .rounded_full()
                            .bg(color(self.palette, C::StatusWarning))
                    })),
            );
        Popover::new("notifications-panel")
            .anchor(POPOVER_TOP_END)
            .trigger(marsa_ui::components::menu_trigger(
                trigger,
                &self.bell_focus,
            ))
            .open(feed.open)
            .on_open_change(cx.listener(|shell, open, _, cx| {
                shell.notifications.set_open(*open);
                cx.notify();
            }))
            .when(feed.open, |popover| {
                popover.child(self.notification_panel(window, cx))
            })
    }

    fn notification_filters(&self, count: usize, cx: &Context<Self>) -> Div {
        let l = self.locale;
        let p = self.palette;
        let feed = &self.notifications;
        let secondary = if feed.groups.is_empty() {
            (
                Filter::Warnings,
                gui::GUI_NOTICES_WARNINGS,
                feed.issues.len(),
            )
        } else {
            (
                Filter::Containers,
                gui::GUI_DESKTOP_CONTAINERS,
                feed.groups.len(),
            )
        };
        row(l).w_full().flex_shrink_0().gap_2().children(
            [(Filter::All, gui::GUI_NOTICES_ALL, count), secondary]
                .into_iter()
                .map(|(filter, key, n)| {
                    let selected = filter == feed.filter;
                    let ink = if selected {
                        C::AccentDefault
                    } else {
                        C::TextMuted
                    };
                    controls::tool(Button::new(("notifications-filter", filter as usize)))
                        .flex_1()
                        .selected(selected)
                        .toggled(selected)
                        .when(selected, |b| b.bg(color(p, C::AccentSubtle)))
                        .accessibility_label(format!("{} {n}", key.text(l)))
                        .child(
                            row(l)
                                .gap_2()
                                .text_color(color(p, ink))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(key.text(l))
                                .child(n.to_string()),
                        )
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.notifications.filter = filter;
                            shell.notifications.scroll = UniformListScrollHandle::new();
                            cx.notify();
                        }))
                }),
        )
    }

    fn notification_panel(&self, window: &Window, cx: &Context<Self>) -> Div {
        let (l, p) = (self.locale, self.palette);
        let feed = &self.notifications;
        let muted = color(p, C::TextMuted);
        let (name, mark) = self.environment_identity(cx);
        let monitoring = self.system.read(cx).monitoring();
        let hours = match monitoring.activity_retention.hours() {
            1 => gui::GUI_ENVIRONMENT_MONITORING_ONE_HOUR,
            6 => gui::GUI_ENVIRONMENT_MONITORING_SIX_HOURS,
            _ => gui::GUI_ENVIRONMENT_MONITORING_ONE_DAY,
        };
        let connected = matches!(
            self.context_engine(cx),
            Some(EngineState::Ready | EngineState::Idle)
        );
        let heading = align(div().flex().flex_col().min_w_0().flex_1(), l)
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(ui_size(18.))
                    .child(gui::GUI_SETTINGS_NOTIFICATIONS.text(l)),
            )
            .child(
                row(l)
                    .gap_2()
                    .text_color(muted)
                    .text_size(ui_size(13.))
                    .child(engine_mark(mark, 26., Some(muted)))
                    .child(div().min_w_0().truncate().child(name))
                    .child(div().size(px(3.)).rounded_full().bg(muted))
                    .child(div().flex_shrink_0().child(hours.text(l))),
            );
        let button = |id: &'static str, label: marsa_ui::TextKey, icon: &'static str| {
            controls::icon_action(Button::new(id).ghost(), label.text(l))
                .child(svg().path(icon).size(px(18.)).text_color(muted))
        };
        let title = row(l)
            .w_full()
            .flex_shrink_0()
            .px_1()
            .gap_1()
            .child(heading)
            .children((monitoring.collect_activity && connected).then(|| {
                use marsa_ui::gpui_component::Disableable as _;
                button(
                    "notifications-refresh",
                    gui::GUI_DESKTOP_REFRESH,
                    "icons/refresh-cw.svg",
                )
                .disabled(feed.pending)
                .on_click(cx.listener(|shell, _, _, cx| shell.refresh_notifications(cx)))
            }))
            .child(
                button("notifications-close", gui::GUI_DESKTOP_CLOSE, "icons/x.svg").on_click(
                    cx.listener(|shell, _, _, cx| {
                        shell.notifications.set_open(false);
                        cx.notify();
                    }),
                ),
            );
        let count = feed.events.as_deref().map_or(0, |events| events.len());
        let enabled = monitoring.collect_activity && connected;
        let message = if !monitoring.collect_activity {
            Some(gui::GUI_ENVIRONMENT_MONITORING_ACTIVITY_DISABLED)
        } else if !connected {
            Some(if self.environment.read(cx).includes_marsa() {
                gui::GUI_DESKTOP_RESOURCES_ARE_AVAILABLE_WHEN_THE_ENGINE_IS_RUNNING
            } else {
                gui::GUI_ENVIRONMENT_OFFLINE
            })
        } else if feed.failed {
            Some(gui::GUI_NOTICES_FAILED)
        } else if feed.events.is_none() {
            Some(gui::GUI_DESKTOP_WORKING)
        } else if count == 0 {
            Some(gui::GUI_ENVIRONMENT_NO_EVENTS)
        } else if feed.filter == Filter::Warnings && feed.issues.is_empty() {
            Some(gui::GUI_NOTICES_CLEAR)
        } else {
            None
        };
        let footer = if enabled {
            gui::GUI_NOTICES_ACTIVITY
        } else {
            gui::GUI_ENVIRONMENT_MANAGE
        };
        let link = controls::action(Button::new("notifications-activity").ghost())
            .flex_shrink_0()
            .w_full()
            .accessibility_label(footer.text(l))
            .child(
                row(l)
                    .gap_2()
                    .text_color(color(p, C::AccentDefault))
                    .child(footer.text(l))
                    .child(
                        marsa_ui::gpui_component::Icon::default()
                            .path(marsa_ui::direction::NEXT_ICON)
                            .size(px(16.))
                            .text_color(color(p, C::AccentDefault)),
                    ),
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                if enabled {
                    shell.navigate(Route::Activity, cx);
                } else {
                    shell.open_contexts(cx);
                }
            }));
        let len = match feed.filter {
            Filter::All => count,
            Filter::Warnings => feed.issues.len(),
            Filter::Containers => feed.groups.len(),
        };
        let height = if message.is_some() {
            256.
        } else {
            let row_height = f32::from(ui_size(62.).to_pixels(window.rem_size()));
            (168. + row_height * len.min(6) as f32).clamp(296., 590.)
        };
        let available = window.viewport_size().height
            - px(
                if workspace::layouts::layout(self.options.design).horizontal {
                    150.
                } else {
                    100.
                },
            );
        let mut body = div()
            .flex()
            .flex_col()
            .gap_2()
            .w(ui_size(396.)
                .to_pixels(window.rem_size())
                .min(window.viewport_size().width - px(58.)))
            .h(px(height).min(available))
            .text_color(color(p, C::TextPrimary))
            .child(title)
            .when(enabled && feed.events.is_some() && !feed.failed, |b| {
                let filters = b.child(self.notification_filters(count, cx));
                if count >= marsa_client::docker::ACTIVITY_LIMIT {
                    filters.child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(gui::GUI_ACTIVITY_LIMITED.text(l)),
                    )
                } else {
                    filters
                }
            });
        if let Some(message) = message {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_4()
                    .gap_3()
                    .child(
                        svg()
                            .path(if feed.failed {
                                "icons/circle-alert.svg"
                            } else if !enabled {
                                "icons/bell-off.svg"
                            } else {
                                "icons/activity.svg"
                            })
                            .size(px(24.))
                            .text_color(muted),
                    )
                    .child(
                        div()
                            .text_size(ui_size(14.))
                            .text_center()
                            .text_color(muted)
                            .child(message.text(l)),
                    ),
            );
        } else if let Some(events) = &feed.events {
            let events = Rc::clone(events);
            let issues = Rc::clone(&feed.issues);
            let groups = Rc::clone(&feed.groups);
            let filter = feed.filter;
            let format = self.display.time_format;
            let list = uniform_list("notification-rows", len, move |range, _, _| {
                range
                    .map(|i| {
                        let (index, grouped) = match filter {
                            Filter::All => (i, None),
                            Filter::Warnings => (issues[i], None),
                            Filter::Containers => (groups[i].0, Some(groups[i].1)),
                        };
                        events[index].row(l, p, format, grouped)
                    })
                    .collect()
            })
            .track_scroll(&feed.scroll)
            .flex_1()
            .min_h_0();
            body = body.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .padding_end(px(14.), cx)
                    .child(list)
                    .vertical_scrollbar(&feed.scroll),
            );
        }
        body.child(
            div()
                .w_full()
                .flex_shrink_0()
                .pt_1()
                .border_t_1()
                .border_color(color(p, C::WorkspaceRule))
                .child(link),
        )
    }
}

#[cfg(feature = "qualification")]
impl Notifications {
    pub(super) fn review(&mut self, case: &str) {
        *self = Self::default();
        if case.ends_with("-failed") {
            self.failed = true;
            return;
        }
        if case.ends_with("-commands") {
            let names = [
                "atlas-api-1",
                "atlas-worker-1",
                "observatory-collector-1",
                "observatory-prometheus-1",
            ];
            self.replace(
                (0..256)
                    .map(|i| Entry {
                        kind: "container".into(),
                        action: ["exec_die", "exec_start", "exec_create"][i % 3].into(),
                        subject: names[i / 3 % names.len()].into(),
                        timestamp: 1766491200 - i as i64,
                    })
                    .collect(),
            );
            return;
        }
        if case.ends_with("-empty") {
            self.replace(Rc::from([]));
            return;
        }
        self.replace(
            [
                ("container", "unhealthy", "observatory-prometheus-1"),
                ("container", "start", "atlas-api-1"),
                ("image", "pull", "redis:7.4-alpine"),
                ("network", "connect", "atlas-network"),
                ("container", "restart", "observatory-collector-1"),
                ("volume", "create", "atlas-data"),
                ("container", "oom", "atlas-worker-1"),
                (
                    "container",
                    "exec_start",
                    "observatory-collector-integration-tests-long-name",
                ),
                ("container", "die", "atlas-worker-1"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (kind, action, subject))| Entry {
                kind: kind.into(),
                action: action.into(),
                subject: subject.into(),
                timestamp: 1766491200 - 150 * i as i64,
            })
            .collect(),
        );
        self.unseen = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_history_of_commands_is_reversible_and_never_masks_other_activity() {
        let mut feed = Notifications::default();
        let mut entries = (0..256)
            .map(|i| Entry {
                kind: "container".into(),
                action: "exec_start".into(),
                subject: format!("app-{}", i % 3),
                timestamp: 512 - i,
            })
            .collect::<Vec<_>>();
        feed.replace(entries.into());
        assert!(feed.filter == Filter::Containers);
        assert_eq!(feed.groups.as_ref(), &[(0, 86), (1, 85), (2, 85)]);
        entries = feed.events.take().unwrap().to_vec();
        assert_eq!(entries.len(), 256);
        entries[255].action = "oom".into();
        feed.replace(entries.into());
        assert!(feed.filter == Filter::All && feed.groups.is_empty());
        assert_eq!(feed.issues.as_ref(), &[255]);
    }

    #[test]
    fn do_not_flag_normal_exits_or_exec_probes() {
        for action in [
            "exec_create",
            "exec_die",
            "die",
            "stop",
            "restart",
            "health_status",
            "pull",
        ] {
            assert!(!warning(action));
        }
        for action in ["failed", "fail", "error", "oom", "unhealthy"] {
            assert!(warning(action));
        }
    }

    #[test]
    fn warnings_filter_preserves_the_order_and_full_list_without_crossing_environments() {
        let mut feed = Notifications::default();
        feed.replace(
            ["start", "oom", "exec_die", "unhealthy"]
                .map(|a| Entry {
                    kind: "container".into(),
                    action: a.into(),
                    subject: "x".into(),
                    timestamp: 1,
                })
                .into_iter()
                .collect(),
        );
        feed.unseen = true;
        feed.set_open(true);
        assert!(!feed.unseen);
        assert_eq!(&*feed.issues, &[1, 3]);
        assert_eq!(feed.events.as_ref().unwrap().len(), 4);
        feed.reset_feed();
        assert!(feed.events.is_none() && feed.issues.is_empty());
        assert!(feed.filter == Filter::All && !feed.unseen);
    }
}
