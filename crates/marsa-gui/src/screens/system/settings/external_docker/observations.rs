//! Read current events and inventory for the active environment.

use std::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};

use crate::screens::{containers::lifecycle_status, workspace::controls::ActionIcon};
use marsa_client::{
    api::{DiskCategory, EngineState, PrunePreviewRequest, PrunePreviewResponse},
    docker::{ContainerId, ContainerSummary, DockerActivity, EnvironmentReport, ExternalEndpoint},
};
use marsa_ui::{
    ColorToken, TextKey,
    direction::LogicalStyle as _,
    gpui::{
        ClipboardItem, Context, Div, ParentElement as _, SharedString, Styled as _, Task,
        UniformListScrollHandle, div, px, uniform_list,
    },
    gpui_component::{Disableable as _, IconName, button::Button, scroll::ScrollableElement as _},
    gui_keys as gui,
    tokens::typography::Role,
};

use super::{SystemView, settings_text};
use crate::screens::{
    common::{ScreenContext, color, panel, row, technical},
    system::activity::utc_time,
};

#[derive(Default)]
pub(in crate::screens::system) struct Observations {
    target: Option<Target>,
    page: Option<Page>,
    generation: u64,
    reading: Load<ResultPage>,
    task: Option<Task<()>>,
    report_scroll: UniformListScrollHandle,
    managed_rows: Weak<BTreeMap<ContainerId, ContainerSummary>>,
    managed_epoch: u64,
}

#[derive(Default)]
enum Load<T> {
    #[default]
    Empty,
    Loading,
    Ready(T),
    Failed,
}

#[derive(Clone, PartialEq, Eq)]
enum Target {
    Marsa,
    External(Box<ExternalEndpoint>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Activity(u32),
    Report,
    Disk,
}

enum ResultPage {
    Activity(Vec<DockerActivity>),
    Report(Arc<EnvironmentReport>),
    Disk(PrunePreviewResponse),
}

fn ordered_report(mut report: EnvironmentReport) -> Arc<EnvironmentReport> {
    report.containers.sort_by(|a, b| a.name.cmp(&b.name));
    Arc::new(report)
}

impl Observations {
    fn managed_report(&mut self, state: &crate::store::AppState) -> Arc<EnvironmentReport> {
        self.select(Some(Target::Marsa), Some(Page::Report));
        // The store replaces its immutable container index on a real change.
        // Keep only its identity, never a retired inventory or its labels.
        let rows = state.containers();
        let source = Arc::downgrade(&rows);
        let images = state.images().len();
        let volumes = Some(state.volumes().len());
        let networks = Some(state.networks().len());
        if self.managed_rows.ptr_eq(&source)
            && self.managed_epoch == state.docker_epoch()
            && let Load::Ready(ResultPage::Report(snapshot)) = &self.reading
            && (
                snapshot.image_count,
                snapshot.volume_count,
                snapshot.network_count,
            ) == (images, volumes, networks)
        {
            return Arc::clone(snapshot);
        }

        let snapshot = ordered_report(EnvironmentReport::from_rows(
            rows.values(),
            images,
            volumes,
            networks,
        ));
        self.managed_rows = source;
        self.managed_epoch = state.docker_epoch();
        self.reading = Load::Ready(ResultPage::Report(Arc::clone(&snapshot)));
        snapshot
    }

    fn select(&mut self, target: Option<Target>, page: Option<Page>) {
        if self.target != target || self.page != page {
            *self = Self {
                target,
                page,
                generation: self.generation.wrapping_add(1),
                ..Self::default()
            };
        }
    }

    pub(in crate::screens::system) fn clear(&mut self) {
        self.select(None, None);
    }

    fn current(&self, generation: u64) -> bool {
        self.generation == generation
    }
}

impl SystemView {
    pub(crate) fn environment_observations_page(
        &mut self,
        report: bool,
        local: bool,
        target: Option<ExternalEndpoint>,
        screen: &ScreenContext<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        if local {
            let ready = screen.state.engine().is_some_and(|engine| {
                matches!(engine.state(), EngineState::Ready | EngineState::Idle)
            });
            return if ready {
                let snapshot = self.environment_observations.managed_report(screen.state);
                report_body(
                    screen,
                    div().flex().flex_col().gap_4(),
                    &snapshot,
                    &self.environment_observations.report_scroll,
                )
            } else {
                self.environment_observations.clear();
                settings_text(
                    screen,
                    Role::Small,
                    gui::GUI_DESKTOP_RESOURCES_ARE_AVAILABLE_WHEN_THE_ENGINE_IS_RUNNING
                        .text(screen.locale),
                    ColorToken::TextMuted,
                )
            };
        }
        let page = if report {
            Page::Report
        } else {
            let preferences = self.monitoring();
            if !preferences.collect_activity {
                return self.activity_disabled(screen);
            }
            Page::Activity(preferences.activity_retention.hours())
        };
        self.environment_observations.select(
            target
                .clone()
                .map(|endpoint| Target::External(Box::new(endpoint))),
            Some(page),
        );
        if target.is_none() {
            return self.offline_observations(screen, cx);
        }
        if matches!(self.environment_observations.reading, Load::Empty) {
            self.load_environment_observations(cx);
        }
        if report {
            self.environment_report(screen, cx)
        } else {
            self.environment_activity(screen, cx)
        }
    }

    pub(crate) fn environment_disk_page(
        &mut self,
        target: Option<ExternalEndpoint>,
        name: &str,
        screen: &ScreenContext<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        self.environment_observations.select(
            target
                .clone()
                .map(|endpoint| Target::External(Box::new(endpoint))),
            Some(Page::Disk),
        );
        let Some(target) = target else {
            return div();
        };
        if matches!(self.environment_observations.reading, Load::Empty) {
            self.load_environment_observations(cx);
        }
        let page = &self.environment_observations.reading;
        let body = self.observation_header(
            screen,
            gui::GUI_ENVIRONMENT_DISK_HELP,
            matches!(page, Load::Loading),
            cx,
        );
        if let Load::Ready(ResultPage::Disk(preview)) = page {
            return body.child(crate::screens::system::disk::external_cleanup(
                screen,
                (name.to_owned(), target.address()),
                preview,
                self.monitoring().show_volume_candidates,
            ));
        }
        body.children(status(
            screen,
            page,
            false,
            gui::GUI_SYSTEM_DISK_INVENTORY_UNAVAILABLE,
        ))
    }

    pub(in crate::screens::system) fn managed_activity_panel(
        &mut self,
        screen: &ScreenContext<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let preferences = self.monitoring();
        if !preferences.collect_activity {
            return self.activity_disabled(screen);
        }
        let ready = screen
            .state
            .engine()
            .is_some_and(|engine| matches!(engine.state(), EngineState::Ready | EngineState::Idle));
        self.environment_observations.select(
            ready.then_some(Target::Marsa),
            Some(Page::Activity(preferences.activity_retention.hours())),
        );
        if !ready {
            return settings_text(
                screen,
                Role::Small,
                gui::GUI_DESKTOP_RESOURCES_ARE_AVAILABLE_WHEN_THE_ENGINE_IS_RUNNING
                    .text(screen.locale),
                ColorToken::TextMuted,
            );
        }
        if matches!(self.environment_observations.reading, Load::Empty) {
            self.load_environment_observations(cx);
        }
        self.environment_activity(screen, cx)
    }

    fn activity_disabled(&mut self, screen: &ScreenContext<'_>) -> Div {
        self.environment_observations.clear();
        settings_text(
            screen,
            Role::Small,
            gui::GUI_ENVIRONMENT_MONITORING_ACTIVITY_DISABLED.text(screen.locale),
            ColorToken::TextMuted,
        )
    }

    fn offline_observations(&self, screen: &ScreenContext<'_>, cx: &Context<Self>) -> Div {
        row(screen.locale)
            .gap_3()
            .items_center()
            .child(settings_text(
                screen,
                Role::Small,
                gui::GUI_ENVIRONMENT_OFFLINE.text(screen.locale),
                ColorToken::TextMuted,
            ))
            .child(
                ActionIcon::Refresh
                    .button("retry-environment-connection")
                    .label(gui::GUI_DESKTOP_REFRESH.text(screen.locale))
                    .disabled(self.external_inventory_pending())
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_external_inventory(cx))),
            )
    }

    fn load_environment_observations(&mut self, cx: &mut Context<Self>) {
        const REFRESH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(15);
        const DISK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60);
        const RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);
        let Some(services) = &self.services else {
            return;
        };
        let observations = &mut self.environment_observations;
        let (Some(target), Some(page)) = (observations.target.clone(), observations.page) else {
            return;
        };
        if observations.task.is_some() {
            return;
        }
        let generation = observations.generation;
        observations.reading = Load::Loading;
        let services = std::sync::Arc::clone(services);
        let timer = cx.background_executor().clone();
        observations.task = Some(cx.spawn(async move |this, cx| {
            loop {
                let result = match (page, &target) {
                    (Page::Activity(hours), target) => {
                        let endpoint = match target {
                            Target::Marsa => None,
                            Target::External(endpoint) => Some(endpoint.as_ref().clone()),
                        };
                        services
                            .engine_activity(endpoint, hours)
                            .result()
                            .await
                            .and_then(Result::ok)
                            .map(ResultPage::Activity)
                    }
                    (Page::Report, Target::External(endpoint)) => {
                        let docker = endpoint.management_client();
                        services
                            .pending(async move {
                                let containers = docker.containers().await?;
                                let images = docker.images().await?;
                                let volumes = docker.volumes().await.ok().map(|items| items.len());
                                let networks =
                                    docker.networks().await.ok().map(|items| items.len());
                                Ok(ResultPage::Report(ordered_report(
                                    EnvironmentReport::from_inventory(
                                        &containers,
                                        images.len(),
                                        volumes,
                                        networks,
                                    ),
                                )))
                            })
                            .result()
                            .await
                            .and_then(Result::ok)
                    }
                    (Page::Disk, Target::External(endpoint)) => {
                        let docker = endpoint.management_client();
                        services
                            .pending(async move {
                                let preview = docker
                                    .cleanup_preview(PrunePreviewRequest {
                                        categories: [
                                            DiskCategory::Containers,
                                            DiskCategory::Images,
                                            DiskCategory::Volumes,
                                            DiskCategory::BuildCache,
                                        ]
                                        .into_iter()
                                        .map(i32::from)
                                        .collect(),
                                        volume_names: Vec::new(),
                                    })
                                    .await?;
                                Ok(ResultPage::Disk(preview))
                            })
                            .result()
                            .await
                            .and_then(Result::ok)
                    }
                    (_, Target::Marsa) => return,
                };
                let retry = result.is_none();
                if this
                    .update(cx, |this, cx| {
                        let observations = &mut this.environment_observations;
                        if !observations.current(generation) {
                            return false;
                        }
                        observations.reading = result.map_or(Load::Failed, Load::Ready);
                        cx.notify();
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    break;
                }
                let interval = match (retry, page) {
                    (true, _) => RETRY_INTERVAL,
                    (false, Page::Disk) => DISK_INTERVAL,
                    (false, _) => REFRESH_INTERVAL,
                };
                timer.timer(interval).await;
            }
        }));
        cx.notify();
    }

    pub(super) fn environment_activity(
        &self,
        screen: &ScreenContext<'_>,
        cx: &Context<Self>,
    ) -> Div {
        let page = &self.environment_observations.reading;
        let period = match self.environment_observations.page {
            Some(Page::Activity(1)) => gui::GUI_ENVIRONMENT_MONITORING_PERIOD_ONE_HOUR,
            Some(Page::Activity(6)) => gui::GUI_ENVIRONMENT_MONITORING_PERIOD_SIX_HOURS,
            _ => gui::GUI_ENVIRONMENT_ACTIVITY_PERIOD,
        };
        let mut body = self.observation_header(screen, period, matches!(page, Load::Loading), cx);
        if let Load::Ready(ResultPage::Activity(events)) = page
            && !events.is_empty()
        {
            if events.len() >= marsa_client::docker::ACTIVITY_LIMIT {
                body = body.child(
                    div()
                        .text_sm()
                        .child(gui::GUI_ACTIVITY_LIMITED.text(screen.locale)),
                );
            }
            body = body.child(panel(screen).gap_1().children(events.iter().map(|event| {
                let time = utc_time(
                    screen.locale,
                    screen.display.time_format,
                    event.timestamp.saturating_mul(1000),
                );
                detail(
                    screen,
                    &event.subject,
                    &format!("{} / {}", event.kind, event.action),
                    technical(&time),
                    ColorToken::TextMuted,
                )
            })));
        }
        body.children(status(
            screen,
            page,
            matches!(page, Load::Ready(ResultPage::Activity(events)) if events.is_empty()),
            gui::GUI_ENVIRONMENT_NO_EVENTS,
        ))
    }

    pub(super) fn environment_report(&self, screen: &ScreenContext<'_>, cx: &Context<Self>) -> Div {
        let page = &self.environment_observations.reading;
        let mut body = self.observation_header(
            screen,
            gui::GUI_ENVIRONMENT_REPORT_HELP,
            matches!(page, Load::Loading),
            cx,
        );
        if let Load::Ready(ResultPage::Report(snapshot)) = page {
            body = report_body(
                screen,
                body,
                snapshot,
                &self.environment_observations.report_scroll,
            );
        }
        body.children(status(screen, page, false, gui::GUI_ENVIRONMENT_NO_EVENTS))
    }

    fn observation_header(
        &self,
        screen: &ScreenContext<'_>,
        help: TextKey,
        busy: bool,
        cx: &Context<Self>,
    ) -> Div {
        div().flex().flex_col().gap_4().child(
            row(screen.locale)
                .gap_3()
                .flex_wrap()
                .items_center()
                .child(
                    settings_text(
                        screen,
                        Role::Small,
                        help.text(screen.locale),
                        ColorToken::TextMuted,
                    )
                    .flex_1()
                    .min_w(px(200.)),
                )
                .child(
                    Button::new("refresh-environment-observations")
                        .outline()
                        .icon(IconName::RefreshCw)
                        .label(gui::GUI_DESKTOP_REFRESH.text(screen.locale))
                        .disabled(busy)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let observations = &mut this.environment_observations;
                            observations.generation = observations.generation.wrapping_add(1);
                            observations.task = None;
                            if matches!(observations.target, Some(Target::External(_))) {
                                this.refresh_external_inventory(cx);
                            }
                            this.load_environment_observations(cx);
                        })),
                ),
        )
    }
}

fn report_text(counts: &[(&str, String)], snapshot: &EnvironmentReport) -> String {
    let mut clipboard = counts
        .iter()
        .map(|(label, value)| format!("{label}  {value}"))
        .collect::<Vec<_>>()
        .join("\n");
    for container in &snapshot.containers {
        use std::fmt::Write as _;
        let _ = write!(
            clipboard,
            "\n{}\t{}\t{}",
            container.name, container.image, container.state
        );
    }
    clipboard
}

fn report_body(
    screen: &ScreenContext<'_>,
    body: Div,
    snapshot: &Arc<EnvironmentReport>,
    scroll: &UniformListScrollHandle,
) -> Div {
    let locale = screen.locale;
    let counts = [
        (gui::GUI_DESKTOP_CONTAINERS, Some(snapshot.containers.len())),
        (gui::GUI_DESKTOP_IMAGES, Some(snapshot.image_count)),
        (gui::GUI_DESKTOP_VOLUMES, snapshot.volume_count),
        (gui::GUI_DESKTOP_NETWORKS, snapshot.network_count),
    ]
    .map(|(key, count)| {
        let value = count.map_or_else(
            || gui::GUI_DESKTOP_UNAVAILABLE.text(locale).to_owned(),
            |count| count.to_string(),
        );
        (key.text(locale), value)
    });
    let copy = Arc::clone(snapshot);
    let copy_counts = counts.clone();
    body.flex_1()
        .min_h_0()
        .child(
            panel(screen)
                .flex_shrink_0()
                .child(
                    row(locale)
                        .gap_3()
                        .flex_wrap()
                        .justify_between()
                        .child(settings_text(
                            screen,
                            Role::Lead,
                            gui::GUI_ENVIRONMENT_REPORT_SUMMARY.text(locale),
                            ColorToken::TextPrimary,
                        ))
                        .child(
                            ActionIcon::Copy
                                .button("copy-environment-report")
                                .outline()
                                .label(gui::GUI_ENVIRONMENT_REPORT_COPY.text(locale))
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(report_text(
                                        &copy_counts,
                                        &copy,
                                    )))
                                }),
                        ),
                )
                .child(
                    row(locale)
                        .gap_3()
                        .flex_wrap()
                        .children(counts.map(|(label, value)| {
                            div()
                                .min_w(px(120.))
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .py_2()
                                .border_t_1()
                                .border_color(color(screen.palette, ColorToken::BorderSubtle))
                                .child(settings_text(
                                    screen,
                                    Role::Small,
                                    label,
                                    ColorToken::TextMuted,
                                ))
                                .child(settings_text(
                                    screen,
                                    Role::Title,
                                    value,
                                    ColorToken::TextPrimary,
                                ))
                        })),
                ),
        )
        .child(
            panel(screen)
                .gap_2()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(
                    settings_text(
                        screen,
                        Role::Lead,
                        gui::GUI_DESKTOP_CONTAINERS.text(locale),
                        ColorToken::TextPrimary,
                    )
                    .flex_shrink_0(),
                )
                .child(if snapshot.containers.is_empty() {
                    settings_text(
                        screen,
                        Role::Small,
                        gui::GUI_ENVIRONMENT_REPORT_NO_CONTAINERS.text(locale),
                        ColorToken::TextMuted,
                    )
                } else {
                    report_rows(screen, Arc::clone(snapshot), scroll)
                }),
        )
}

fn report_rows(
    screen: &ScreenContext<'_>,
    snapshot: Arc<EnvironmentReport>,
    scroll: &UniformListScrollHandle,
) -> Div {
    let (locale, palette, display) = (screen.locale, screen.palette, screen.display);
    let state = screen.state.clone();
    let list = uniform_list(
        "environment-report-rows",
        snapshot.containers.len(),
        move |range, _, cx| {
            #[cfg(feature = "qualification")]
            crate::screens::containers::qualification::count_rows(range.len());
            let screen = ScreenContext {
                locale,
                palette,
                display,
                state: &state,
                services: None,
            };
            range
                .map(|index| {
                    let container = &snapshot.containers[index];
                    let (label, tone) = lifecycle_status(&container.state, locale);
                    detail(
                        &screen,
                        &container.name,
                        &container.image,
                        label.into(),
                        tone,
                    )
                    .w_full()
                    .padding_end(px(14.), cx)
                })
                .collect()
        },
    )
    .track_scroll(scroll)
    .flex_1()
    .min_h_0();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(list)
        .vertical_scrollbar(scroll)
}

fn detail(
    screen: &ScreenContext<'_>,
    title: &str,
    metadata: &str,
    annotation: SharedString,
    tone: ColorToken,
) -> Div {
    row(screen.locale)
        .flex_wrap()
        .justify_between()
        .gap_2()
        .py_2()
        .border_t_1()
        .border_color(color(screen.palette, ColorToken::BorderSubtle))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w(px(185.))
                .child(
                    settings_text(
                        screen,
                        Role::Label,
                        technical(title),
                        ColorToken::TextPrimary,
                    )
                    .truncate(),
                )
                .child(
                    settings_text(
                        screen,
                        Role::Small,
                        technical(metadata),
                        ColorToken::TextMuted,
                    )
                    .truncate(),
                ),
        )
        .child(settings_text(screen, Role::Small, annotation, tone))
}

fn status<T>(
    screen: &ScreenContext<'_>,
    page: &Load<T>,
    empty: bool,
    empty_key: TextKey,
) -> Option<Div> {
    let (label, token) = match page {
        Load::Empty | Load::Loading => (gui::GUI_DESKTOP_WORKING, ColorToken::TextMuted),
        Load::Ready(_) if empty => (empty_key, ColorToken::TextMuted),
        Load::Ready(_) => return None,
        Load::Failed => (gui::GUI_DESKTOP_UNAVAILABLE, ColorToken::StatusWarning),
    };
    Some(settings_text(
        screen,
        Role::Small,
        label.text(screen.locale),
        token,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_reuse_one_sorted_projection_until_the_inventory_changes() {
        use crate::store::{AppState, ResourceSnapshot};
        use marsa_ui::Locale;

        let summary = |id: u8, name: &str, state: &str| {
            serde_json::from_value(serde_json::json!({
                "Id": format!("{id:064x}"),
                "Names": [format!("/{name}")],
                "Image": "example/service:stable",
                "ImageID": "sha256:abc",
                "State": state,
                "Status": state,
                "Created": 1
            }))
            .unwrap()
        };
        let mut state = AppState::index_resources(ResourceSnapshot {
            containers: vec![summary(1, "z", "created"), summary(2, "a", "restarting")],
            ..Default::default()
        });
        let mut observations = Observations::default();
        let first = observations.managed_report(&state);
        assert_eq!(
            report_text(&[("Containers", "2".into())], &first),
            "Containers  2\na\texample/service:stable\trestarting\nz\texample/service:stable\tcreated"
        );
        assert_eq!(
            lifecycle_status(&first.containers[0].state, Locale::Arabic).0,
            gui::GUI_OVERVIEW_RESTARTING.text(Locale::Arabic)
        );
        assert_eq!(
            lifecycle_status(&first.containers[1].state, Locale::Arabic).0,
            "أُنشئت"
        );
        for _ in 0..100 {
            assert!(Arc::ptr_eq(&first, &observations.managed_report(&state)));
        }

        state.replace_containers(vec![summary(1, "z", "created"), summary(2, "a", "running")]);
        assert!(observations.managed_rows.upgrade().is_none());
        let second = observations.managed_report(&state);
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(second.containers[0].state, "running");
        let retained = Arc::downgrade(&second);
        drop(second);
        observations.clear();
        assert!(retained.upgrade().is_none());
    }

    #[test]
    fn leaving_and_returning_rejects_an_earlier_read_of_the_same_page() {
        let mut observations = Observations::default();
        observations.select(None, Some(Page::Activity(24)));
        let first = observations.generation;
        observations.select(None, Some(Page::Disk));
        observations.select(None, Some(Page::Activity(24)));
        assert!(!observations.current(first));
        assert!(observations.current(observations.generation));
    }
}
