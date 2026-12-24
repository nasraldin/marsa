//! Share one bounded activity read between the bell, Overview and opt-in
//! macOS health alerts. Only the latter can keep the reader alive offscreen.

use std::time::{Duration, SystemTime};

use marsa_client::{api::EngineState, docker::ExternalEndpoint};
use marsa_ui::{
    gpui::{App, Context, SystemNotification, Task},
    gui_keys as gui,
};

use super::{Desktop, PREVIEW, Route, notifications};

const TAG: &str = "marsa-container-health";
const POLL_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Clone, Eq, PartialEq)]
enum Engine {
    Marsa(u64),
    External(Box<ExternalEndpoint>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Watch {
    panel: bool,
    hours: u32,
    notify: bool,
    repeat: Option<Duration>,
    dashboard: bool,
}

impl Watch {
    fn new(
        visible: bool,
        open: bool,
        monitor: bool,
        dashboard: bool,
        notify: bool,
        hours: u32,
    ) -> Option<Self> {
        let panel = visible && open;
        let automatic = visible && monitor;
        if !panel && !automatic && !notify {
            return None;
        }
        let repeat = if notify || (automatic && panel) {
            Some(POLL_INTERVAL)
        } else if automatic {
            Some(Duration::from_secs(60))
        } else {
            None
        };
        Some(Self {
            panel,
            hours: if panel { hours } else { 1 },
            notify,
            repeat,
            dashboard: automatic && dashboard,
        })
    }
}

#[derive(Default)]
pub(super) struct HealthAlerts {
    engine: Option<Engine>,
    watch: Option<Watch>,
    task: Option<Task<()>>,
    posted: bool,
    cursor: HealthCursor,
}

impl Desktop {
    fn current_health_engine(&self, cx: &App) -> Option<Engine> {
        if self.onboarding.is_some() || !self.system.read(cx).monitoring().collect_activity {
            return None;
        }
        if self.environment.read(cx).includes_marsa() {
            matches!(self.engine(), Some(EngineState::Ready | EngineState::Idle))
                .then_some(Engine::Marsa(self.state.docker_epoch()))
        } else {
            self.active_workspace(cx)
                .map(|workspace| Engine::External(Box::new(workspace.endpoint.clone())))
        }
    }

    pub(super) fn refresh_notifications(&mut self, cx: &mut Context<Self>) {
        self.health_alerts.watch = None;
        self.health_alerts.task = None;
        cx.notify();
    }

    pub(super) fn monitor_environment_health(&mut self, visible: bool, cx: &mut Context<Self>) {
        let Some(services) = self.services.clone() else {
            return;
        };
        let engine = self.current_health_engine(cx);
        let monitoring = self.system.read(cx).monitoring();
        let watch = engine.as_ref().and_then(|_| {
            Watch::new(
                PREVIEW && visible,
                self.notifications.open,
                self.options.overview.monitoring && self.route != Route::Activity,
                self.route == Route::Overview && self.overview.wants_events(),
                monitoring.notify_unhealthy,
                monitoring.activity_retention.hours(),
            )
        });
        let alerts = &mut self.health_alerts;
        let switched = alerts.engine != engine;
        if !switched && alerts.watch == watch {
            return;
        }
        if (switched || !monitoring.notify_unhealthy) && alerts.posted {
            drop(cx.dismiss_system_notification(TAG));
            alerts.posted = false;
        }
        if switched {
            self.notifications.reset_feed();
        }
        if switched || (monitoring.notify_unhealthy && !alerts.watch.is_some_and(|w| w.notify)) {
            alerts.cursor = HealthCursor(unix_nanos());
        }
        alerts.engine = engine.clone();
        alerts.watch = watch;
        alerts.task = None;
        self.notifications.pending = watch.is_some();
        if self.notifications.open {
            self.notifications.failed = false;
        }
        let Some((engine, watch)) = engine.zip(watch) else {
            return;
        };
        let endpoint = match &engine {
            Engine::Marsa(_) => None,
            Engine::External(endpoint) => Some(endpoint.as_ref().clone()),
        };
        let timer = cx.background_executor().clone();
        alerts.task = Some(cx.spawn(async move |this, cx| {
            loop {
                let events = services
                    .engine_activity(endpoint.clone(), watch.hours)
                    .result()
                    .await
                    .and_then(Result::ok);
                let now = unix_nanos();
                if this
                    .update(cx, |this, cx| {
                        if this.health_alerts.watch != Some(watch)
                            || this.current_health_engine(cx).as_ref() != Some(&engine)
                        {
                            return false;
                        }
                        let alerts = &mut this.health_alerts;
                        let notices = &mut this.notifications;
                        let had_marker = notices.unseen;
                        let mut changed =
                            notices.open && (notices.pending || notices.failed != events.is_none());
                        notices.pending = false;
                        notices.failed = events.is_none();
                        if watch.dashboard {
                            changed |= this
                                .overview
                                .update_events(events.as_deref(), now / 1_000_000_000);
                        }
                        if let Some(events) = events {
                            let previous = alerts.cursor.0;
                            let unhealthy = alerts.cursor.observe(
                                events
                                    .iter()
                                    .map(|e| (e.timestamp_nanos(), e.is_unhealthy())),
                                now,
                            );
                            if watch.notify && unhealthy {
                                cx.show_system_notification(SystemNotification {
                                    tag: TAG.into(),
                                    title: gui::GUI_ENVIRONMENT_MONITORING_NOTIFICATION_TITLE
                                        .text(this.locale)
                                        .into(),
                                    body: gui::GUI_ENVIRONMENT_MONITORING_NOTIFICATION_BODY
                                        .text(this.locale)
                                        .into(),
                                    actions: Vec::new(),
                                });
                                alerts.posted = true;
                            }
                            if watch.panel && notices.open {
                                changed |= notices.publish(events);
                            } else if PREVIEW {
                                notices.unseen |= unhealthy
                                    || events.iter().any(|e| {
                                        e.timestamp_nanos() > previous
                                            && e.timestamp_nanos() <= now
                                            && notifications::warning(&e.action)
                                    });
                            }
                        }
                        if changed || notices.unseen != had_marker {
                            cx.notify();
                        }
                        true
                    })
                    .ok()
                    != Some(true)
                {
                    return;
                }
                let Some(interval) = watch.repeat else {
                    return;
                };
                timer.timer(interval).await;
            }
        }));
    }
}

#[derive(Default)]
struct HealthCursor(i64);

impl HealthCursor {
    fn observe(&mut self, events: impl IntoIterator<Item = (i64, bool)>, now: i64) -> bool {
        let previous = self.0;
        let mut alert = false;
        for (observed, unhealthy) in events {
            if observed > previous && observed <= now {
                self.0 = self.0.max(observed);
                alert |= unhealthy;
            }
        }
        alert
    }
}

fn unix_nanos() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |time| i64::try_from(time.as_nanos()).unwrap_or(i64::MAX))
}

#[cfg(test)]
mod tests {
    use super::{HealthCursor, POLL_INTERVAL, Watch};

    #[test]
    fn hidden_windows_do_not_poll_except_for_enabled_system_alerts() {
        assert!(Watch::new(false, true, true, true, false, 24).is_none());
        let background = Watch::new(false, true, true, true, true, 24).unwrap();
        assert!(!background.panel && !background.dashboard);
        assert_eq!(background.hours, 1);
        assert_eq!(background.repeat, Some(POLL_INTERVAL));
    }

    #[test]
    fn a_manual_look_when_paused_never_enables_monitoring() {
        assert!(Watch::new(true, false, false, false, false, 24).is_none());
        let read = Watch::new(true, true, false, true, false, 6).unwrap();
        assert_eq!(read.hours, 6);
        assert!(read.repeat.is_none());
        assert!(!read.dashboard);
    }

    #[test]
    fn opening_the_bell_requests_the_full_retention_even_when_alerts_are_on() {
        for hours in [1, 6, 24] {
            let open = Watch::new(true, true, true, true, true, hours).unwrap();
            let shut = Watch::new(true, false, true, true, true, hours).unwrap();
            assert!(open != shut);
            assert_eq!(open.hours, hours);
            assert_eq!(shut.hours, 1);
            assert!(open.dashboard && open.panel);
        }
    }

    #[test]
    fn health_notifications_ignore_history_duplicates_and_future_entries() {
        let mut alpha = HealthCursor(30);
        assert!(!alpha.observe([(20, true), (40, false), (200, true)], 50));
        assert!(alpha.observe([(61, false), (60, true)], 65));
        assert!(!alpha.observe([(60, true), (61, false)], 65));

        let mut beta = HealthCursor(66);
        assert!(!beta.observe([(60, true), (65, true)], 70));
        assert!(beta.observe([(80, true)], 81));
    }
}
