//! Translate lifecycle indicators independently from daemon diagnostic details.

use marsa_client::api::EngineState;
use marsa_ui::components::manta::Manta;
use marsa_ui::gpui::{App, Global};
use marsa_ui::tokens::typography::ui_size;
use marsa_ui::{
    ColorToken, Locale, Palette,
    gpui::{Div, ParentElement, Styled, div, px},
};
use std::time::{Duration, Instant};

use crate::screens::common::{color, copy, row};

pub(crate) fn text(locale: Locale, state: Option<EngineState>) -> &'static str {
    let (en, ar) = match state {
        Some(EngineState::Ready | EngineState::Idle) => ("Engine running", "المحرّك قيد التشغيل"),
        Some(EngineState::Stopped) => ("Engine stopped", "المحرّك متوقف"),
        Some(EngineState::Starting | EngineState::Booting) => {
            ("Engine starting", "جارٍ تشغيل المحرّك")
        }
        Some(EngineState::Paused) => ("Engine paused", "المحرّك متوقف مؤقتًا"),
        Some(EngineState::Stopping) => ("Engine stopping", "جارٍ إيقاف المحرّك"),
        Some(EngineState::Failed) => ("Engine failed", "تعطّل المحرّك"),
        _ => ("Daemon unavailable", "الخدمة غير متاحة"),
    };
    copy(locale, en, ar)
}

pub(crate) fn compact_badge(locale: Locale, palette: Palette, state: Option<EngineState>) -> Div {
    let text = match state {
        Some(EngineState::Ready | EngineState::Idle) => {
            marsa_ui::gui_keys::GUI_DESKTOP_RUNNING.text(locale)
        }
        Some(EngineState::Stopped) => marsa_ui::gui_keys::GUI_DESKTOP_STOPPED.text(locale),
        Some(EngineState::Paused) => marsa_ui::gui_keys::GUI_DESKTOP_PAUSED.text(locale),
        _ => text(locale, state),
    };
    badge_with_text(locale, palette, state, text)
}

pub(super) fn inline_badge(
    locale: Locale,
    palette: Palette,
    state: Option<EngineState>,
    label: &'static str,
) -> Div {
    let foreground = color(palette, themes(state).0);
    row(locale)
        .gap_2()
        .text_size(ui_size(12.))
        .text_color(foreground)
        .child(
            div()
                .size(px(7.))
                .flex_shrink_0()
                .rounded_full()
                .bg(foreground),
        )
        .child(div().min_w_0().truncate().child(label))
}

pub(crate) fn badge_with_text(
    locale: Locale,
    palette: Palette,
    state: Option<EngineState>,
    label: &'static str,
) -> Div {
    let (foreground, background) = themes(state);
    row(locale)
        .gap_2()
        .px_2()
        .py_1()
        .rounded_full()
        .text_xs()
        .bg(color(palette, background))
        .text_color(color(palette, foreground))
        .child(
            div()
                .size(px(7.))
                .rounded_full()
                .bg(color(palette, foreground)),
        )
        .child(label)
}

pub(super) fn themes(state: Option<EngineState>) -> (ColorToken, ColorToken) {
    match state {
        Some(EngineState::Ready | EngineState::Idle) => {
            (ColorToken::StatusRunning, ColorToken::StatusRunningBg)
        }
        Some(EngineState::Starting | EngineState::Booting) => {
            (ColorToken::StatusStarting, ColorToken::StatusStartingBg)
        }
        Some(EngineState::Paused | EngineState::Stopping) => {
            (ColorToken::StatusPaused, ColorToken::StatusPausedBg)
        }
        Some(EngineState::Failed) => (ColorToken::StatusError, ColorToken::StatusErrorBg),
        _ => (ColorToken::StatusStopped, ColorToken::StatusStoppedBg),
    }
}

// Only an available engine has an unadorned mark. Provide a shape as well
// as a colour cue for every other state, including with Reduce Motion.
pub(super) fn engine_symbol(state: Option<EngineState>) -> Option<&'static str> {
    match state {
        Some(EngineState::Ready | EngineState::Idle) => None,
        Some(EngineState::Stopped) => Some("icons/circle-stop.svg"),
        Some(EngineState::Starting | EngineState::Booting) => Some("icons/hourglass.svg"),
        Some(EngineState::Paused) => Some("icons/circle-pause.svg"),
        Some(EngineState::Stopping) => Some("icons/clock.svg"),
        Some(EngineState::Failed) => Some("icons/circle-alert.svg"),
        _ => Some("icons/unplug.svg"),
    }
}

// Claim the launch once per app, including when macOS reopens a closed window.
struct LaunchClaimed;
impl Global for LaunchClaimed {}

/// Start the budget when the first workspace actually becomes visible.
/// GPUI owns WebP timing. The deadline prevents replay on a later render.
pub(super) enum Intro {
    Waiting,
    Playing { start: Instant, compact: bool },
}

impl Intro {
    pub(super) fn claim(cx: &mut App) -> Option<Self> {
        if cx.has_global::<LaunchClaimed>() {
            return None;
        }
        cx.set_global(LaunchClaimed);
        Some(Self::Waiting)
    }

    pub(super) fn allows(&mut self, now: Instant, compact: bool) -> bool {
        match *self {
            Self::Waiting => {
                *self = Self::Playing {
                    start: now,
                    compact,
                };
                true
            }
            Self::Playing {
                start,
                compact: original,
            } => compact == original && now.duration_since(start) < Duration::from_millis(40 * 85),
        }
    }
}

/// Only an available local engine gets the coloured ray. Idle here means
/// the daemon is ready, independent of whether the window has focus.
pub(super) fn artwork(engine: Option<EngineState>, allow_motion: bool) -> Manta {
    match engine {
        Some(EngineState::Ready | EngineState::Idle) if allow_motion => Manta::Swimming,
        Some(EngineState::Ready | EngineState::Idle) => Manta::Rest,
        _ => Manta::Stopped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_visible_frame_starts_one_budget_across_redraws() {
        let mut intro = Intro::Waiting;
        let first = Instant::now() + Duration::from_secs(10);
        assert!(intro.allows(first, false));
        assert!(intro.allows(first + Duration::from_secs(2), false));
        assert!(!intro.allows(first + Duration::from_millis(3400), false));
        assert!(!intro.allows(first + Duration::from_secs(10), true));
    }

    #[test]
    fn local_engine_and_motion_policy_select_the_ray_independently() {
        use EngineState::*;
        for state in [Ready, Idle] {
            assert_eq!(artwork(Some(state), true), Manta::Swimming);
            assert_eq!(artwork(Some(state), false), Manta::Rest);
        }
        for state in [
            Stopped,
            Starting,
            Booting,
            Paused,
            Stopping,
            Failed,
            Unspecified,
        ] {
            assert_eq!(artwork(Some(state), true), Manta::Stopped);
            assert_eq!(artwork(Some(state), false), Manta::Stopped);
        }
        assert_eq!(artwork(None, true), Manta::Stopped);
    }

    #[test]
    fn only_running_engines_show_the_unadorned_mark() {
        use EngineState::*;
        for state in [Ready, Idle] {
            assert_eq!(engine_symbol(Some(state)), None);
        }
        for state in [
            Stopped,
            Starting,
            Booting,
            Paused,
            Stopping,
            Failed,
            Unspecified,
        ] {
            assert!(engine_symbol(Some(state)).is_some(), "{state:?}");
        }
        assert!(engine_symbol(None).is_some());
        assert_ne!(engine_symbol(Some(Paused)), engine_symbol(Some(Stopped)));
        assert_ne!(engine_symbol(Some(Failed)), engine_symbol(None));
    }
}
