//! Project retained engine events once per refresh. A burst of routine
//! Docker exec probes should not push lifecycle events out of the preview.
use super::*;
use marsa_client::docker::DockerActivity;
use marsa_ui::Locale;

#[derive(Default)]
pub(in crate::desktop::overview) struct Activity {
    pub(super) rows: Vec<Event>,
    pub(super) repeated: bool,
    pub(super) failed: bool,
}
pub(super) struct Event {
    pub(super) route: Route,
    pub(super) warning: bool,
    action: String,
    subject: String,
    timestamp: i64,
    probes: usize,
}
impl Event {
    pub(super) fn label(&self, l: Locale) -> SharedString {
        let key = match self.action.as_str() {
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
            _ => return technical(&self.action),
        };
        key.text(l).into()
    }
    pub(super) fn subject(&self, l: Locale) -> SharedString {
        if self.probes > 0 {
            format!("{} · {}", Route::Containers.name(l), self.probes).into()
        } else {
            technical(&self.subject)
        }
    }
    pub(super) fn age(&self, l: Locale) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if self.timestamp <= 0 {
            return "—".into();
        }
        match now.saturating_sub(self.timestamp as u64) / 60 {
            0 => gui::GUI_DASHBOARD_NOW.text(l).to_owned(),
            mins => format!("{mins} {}", gui::GUI_DASHBOARD_MINUTE.text(l)),
        }
    }
}

impl Activity {
    pub(in crate::desktop::overview) fn project(events: Vec<DockerActivity>) -> Self {
        let mut result = Self::default();
        let mut probes = 0;
        let mut last = 0;
        let mut restarts = BTreeMap::<(String, String), Vec<i64>>::new();
        for e in events {
            let failed = matches!(e.action.as_str(), "failed" | "error" | "fail");
            result.failed |= failed;
            if e.kind == "container" {
                if e.action.starts_with("exec_") {
                    probes += 1;
                    last = last.max(e.timestamp);
                    continue;
                }
                if matches!(e.action.as_str(), "restart" | "die")
                    && !e.subject.is_empty()
                    && e.timestamp > 0
                {
                    restarts
                        .entry((e.subject.clone(), e.action.clone()))
                        .or_default()
                        .push(e.timestamp);
                }
            }
            if result.rows.len() < 5 {
                let route = match e.kind.as_str() {
                    "container" => Route::Containers,
                    "image" => Route::Images,
                    "volume" => Route::Volumes,
                    "network" => Route::Networks,
                    "daemon" => Route::Machine,
                    _ => Route::Activity,
                };
                result.rows.push(Event {
                    route,
                    warning: e.is_unhealthy() || failed,
                    action: e.action,
                    subject: e.subject,
                    timestamp: e.timestamp,
                    probes: 0,
                });
            }
        }
        result.repeated = restarts
            .values()
            .any(|times| times.windows(3).any(|t| t[0].abs_diff(t[2]) <= 120));
        if probes > 0 && result.rows.len() < 5 {
            result.rows.push(Event {
                route: Route::Containers,
                warning: false,
                action: "exec".into(),
                subject: String::new(),
                timestamp: last,
                probes,
            });
        }
        result
    }

    #[cfg(feature = "qualification")]
    pub(in crate::desktop::overview) fn fixture() -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        Self {
            rows: [
                (Route::Containers, "restart", "observatory-collector-1", 1),
                (Route::Containers, "start", "atlas-api-1", 4),
                (Route::Images, "pull", "redis:7.4-alpine", 12),
            ]
            .map(|(route, action, subject, age)| Event {
                route,
                warning: false,
                action: action.into(),
                subject: subject.into(),
                timestamp: now - age * 60,
                probes: 0,
            })
            .into(),
            ..Default::default()
        }
    }
}
