//! Service-free native desktop captures. Exercise the real shell, including its overlays.
use super::*;
use crate::screens::{containers::qualification::snapshot, system::SettingsTab};
use marsa_client::docker::DockerInventory;
use marsa_ui::{
    direction,
    gpui::{Bounds, WindowBounds, WindowOptions, size},
    gpui_component::Root,
};
use std::{path::PathBuf, time::Instant};

use marsa_ui::preferences::{PageCorners, WorkspaceDesign};

#[cfg(feature = "design-preview")]
mod v3;

#[cfg(feature = "design-preview")]
mod hardening;

fn design(name: &str) -> WorkspaceDesign {
    match name.split('-').next() {
        Some("harbor" | "onboarding" | "style" | "switch") => WorkspaceDesign::Harbor,
        Some("sample") => workspace::layouts::fixture()
            .map(|item| item.id)
            .unwrap_or_default(),
        Some("studio") => WorkspaceDesign::Studio,
        Some("tide") => WorkspaceDesign::Tide,
        _ => WorkspaceDesign::Lagoon,
    }
}

/// The desktop binary is the only entry point for this mode. Interactive
/// fixtures and gallery captures never acquire service handles.
#[cfg(feature = "design-preview")]
pub(super) fn live() -> bool {
    std::env::var("MARSA_REVIEW").as_deref() == Ok("live")
}

#[cfg(feature = "design-preview")]
pub(super) fn external(
    window: &mut Window,
    locale: Locale,
    focus: FocusHandle,
    cx: &mut Context<Desktop>,
) -> Desktop {
    bind_keys(cx);
    let services = Services::external_preview().ok().map(Arc::new);
    if let Some(service) = services.as_ref().map(Arc::downgrade) {
        cx.on_release(move |_, _| {
            if let Some(service) = service.upgrade() {
                service.close();
            }
        })
        .detach();
    }
    let mut shell = Desktop::compose(window, locale, services, focus, cx);
    shell.initial_socket = std::env::var("DOCKER_HOST")
        .ok()
        .and_then(|host| host.strip_prefix("unix:///").map(|path| format!("/{path}")));
    shell.restore_review(window, cx);
    shell
}

impl Desktop {
    fn restore_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::env::var_os("MARSA_REVIEW_LARGE").is_some() {
            window.resize(size(px(1440.), px(900.)));
        }
        let variant = std::env::var("MARSA_REVIEW_VARIANT").unwrap_or_default();
        if variant.starts_with("ar-") {
            self.locale = Locale::Arabic;
            direction::set_locale(self.locale, cx);
        }
        self.appearance_preference = if variant.ends_with("-dark") {
            Theme::Dark
        } else if variant.ends_with("-light") {
            Theme::Light
        } else {
            Theme::System
        };
        if PREVIEW {
            let requested = std::env::var("MARSA_REVIEW_DESIGN").unwrap_or_default();
            let (stored, recovered) = appearance::load_profile();
            self.profile_notice = recovered.then_some(gui::GUI_PREVIEW_RECOVERY);
            let mut options = stored.unwrap_or_default();
            if stored.is_none() || !requested.is_empty() {
                if !requested.is_empty() {
                    options.select(design(&requested));
                }
                options.language = if variant.starts_with("ar-") {
                    Language::Arabic
                } else {
                    Language::English
                };
                options.theme = self.appearance_preference;
            }
            self.apply_options(options, window, cx);
        }
        self.sync_appearance(window, cx);
    }
}

pub(crate) fn workspace(window: &mut Window, cx: &mut App, state: AppState) -> Entity<Desktop> {
    // GPUI appends bindings to the application keymap. Opening another
    // snapshot or reopening the preview must not register them again.
    if cx
        .key_bindings()
        .borrow()
        .bindings_for_action(&OpenCommandPalette)
        .next()
        .is_none()
    {
        bind_keys(cx);
    }
    cx.new(|cx| {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut shell = Desktop::compose(window, Locale::EnglishUs, None, focus, cx);
        if std::env::var("MARSA_REVIEW").as_deref() == Ok("interactive") {
            shell.restore_review(window, cx);
            if PREVIEW {
                // The native host installs its own focus handle after creating
                // Desktop. Restore the workspace context once Root is mounted
                // so shortcuts work before the first mouse click.
                let onboard = std::env::var_os("MARSA_REVIEW_ONBOARD").is_some();
                cx.on_next_frame(window, move |shell, window, cx| {
                    shell.focus.focus(window, cx);
                    if onboard {
                        shell.select_style(true, window, cx);
                    }
                });
            }
            if PREVIEW && std::env::var_os("MARSA_REVIEW_TOUR").is_some() {
                tour(window, cx);
            }
        }
        shell.route = Route::Containers;
        shell.state = state.clone();
        shell
            .containers
            .update(cx, |view, cx| view.review_state(state, "main", window, cx));
        shell
    })
}

pub(crate) async fn capture(
    app: &mut gpui::AsyncApp,
    generate: impl Fn(usize) -> DockerInventory,
) -> Result<(), String> {
    #[cfg(feature = "design-preview")]
    if let Ok(mode) = std::env::var("MARSA_REVIEW")
        && matches!(mode.as_str(), "launch" | "redraw")
    {
        return hardening::probe(app, generate, mode == "redraw").await;
    }
    #[cfg(feature = "design-preview")]
    if let Ok(mode) = std::env::var("MARSA_REVIEW")
        && matches!(mode.as_str(), "stress" | "matrix")
    {
        return v3::run(app, generate, &mode).await;
    }
    let folder =
        PathBuf::from(std::env::var_os("MARSA_CAPTURE_DIR").ok_or("capture directory required")?);
    let bench = std::env::var("MARSA_REVIEW").as_deref() == Ok("bench");
    let mut cases = vec!["main".to_string()];
    if !bench {
        cases.extend(
            [
                "harbor-overview",
                "harbor-overview-sampled",
                "studio-overview",
                "tide-overview",
                "lagoon-overview",
                "harbor-overview-min",
                "studio-overview-min",
                "tide-overview-min",
                "lagoon-overview-min",
                "harbor-overview-folded",
                "studio-overview-folded",
                "tide-overview-folded",
                "lagoon-overview-folded",
                "harbor-overview-settings",
                "studio-overview-paused",
                "studio-overview-expanded",
                "harbor-overview-expanded-min",
                "tide-overview-stopped",
                "lagoon-overview-compact",
                "harbor",
                "harbor-min",
                "harbor-cards",
                "harbor-cards-compact",
                "harbor-cards-appearance",
                "harbor-metrics-id",
                "harbor-cards-long",
                "harbor-cards-hidden",
                "harbor-cards-menu",
                "harbor-cards-pending",
                "view-options",
                "onboarding-colors",
                "onboarding-colors-min",
                "onboarding-colors-large-text",
                "onboarding-large-text",
                "style-large-text",
                "onboarding-studio",
                "style-lagoon",
                "style-tide",
                "harbor-compact",
                "harbor-collapsed",
                "harbor-appearance",
                "harbor-wide",
                "harbor-large-text",
                "harbor-summary",
                "harbor-stacked",
                "harbor-flat",
                "harbor-metrics",
                "harbor-cards-min",
                "studio-cards-min",
                "tide-cards-min",
                "lagoon-cards-min",
                "onboarding",
                "onboarding-min",
                "style-selector",
                "style-min",
                "sample",
                "switch",
                "lagoon",
                "studio",
                "tide",
                "lagoon-notifications",
                "studio-notifications",
                "harbor-notifications",
                "tide-notifications",
                "studio-notifications-large-text",
                "harbor-notifications-warnings",
                "lagoon-notifications-commands",
                "harbor-notifications-empty",
                "tide-notifications-failed",
                "lagoon-notifications-stopped",
                "lagoon-engine",
                "studio-engine",
                "tide-engine",
                "harbor-engine",
                "lagoon-style-menu",
                "studio-style-menu",
                "tide-style-menu",
                "harbor-style-menu",
                "tide-fit",
                "tide-large-text",
                "tide-collapsed",
                "studio-collapsed",
                "lagoon-cards",
                "studio-cards",
                "tide-cards",
                "lagoon-compact",
                "studio-compact",
                "tide-compact",
                "lagoon-min",
                "studio-min",
                "tide-min",
                "expanded",
                "studio-appearance",
                "tide-appearance",
                "lagoon-toolbar",
                "tide-toolbar",
                "studio-toolbar",
                "harbor-toolbar",
                "tide-layout",
                "harbor-layout",
                "studio-layout",
                "lagoon-layout",
                "studio-subtle",
                "studio-soft",
                "lagoon-subtle",
                "lagoon-soft",
                "tide-subtle",
                "tide-soft",
                "harbor-subtle",
                "harbor-soft",
                "tide-appearance-min",
                "harbor-appearance-large-text",
                "custom-editor",
                "reset",
                "lagoon-running",
                "studio-running",
                "soft",
                "reverse",
                "appearance",
                "ocean",
                "fern",
                "violet",
                "custom",
                "tint",
                "solid",
                "invalid",
                "columns",
                "narrow-editor",
                "inventory",
                "project",
                "matching",
                "mixed",
                "context",
                "advanced",
                "menu",
                "hover",
                "hidden",
                "large-text",
                "small-text",
                "calm",
                "developer",
                "compact",
                "create",
                "single",
                "multi",
                "all",
                "filter",
                "search",
                "none",
                "focus",
                "confirm",
                "pending",
                "failure",
                "empty",
                "one",
                "long",
                "offline",
                "failed",
                "loading",
                "stopped",
                "harbor-stopped",
                "studio-stopped",
                "tide-stopped",
                "paused",
                "idle",
                "stopping",
                "collapsed",
                "palette",
                "list",
                "cards",
                "tree",
                "detail",
                "logs",
                "terminal",
                "stats",
                "files",
                "inspect",
                "setup",
                "minimum",
                "narrow",
                "medium",
                "laptop",
                "desktop",
                "wide",
                "large",
            ]
            .into_iter()
            .map(String::from),
        );
        cases.extend(
            Route::WORKSPACE
                .into_iter()
                .chain(Route::SYSTEM)
                .map(|r| format!("{r:?}")),
        );
        cases.extend(
            SettingsTab::GROUPS
                .iter()
                .flat_map(|(_, tabs)| tabs.iter().map(|t| format!("settings-{t:?}"))),
        );
    }
    let viewport = std::env::var("MARSA_REVIEW_SIZE")
        .ok()
        .map(|size| match size.as_str() {
            "960x600" => Ok((960., 600.)),
            "1024x768" => Ok((1024., 768.)),
            "1280x800" => Ok((1280., 800.)),
            "1440x900" => Ok((1440., 900.)),
            "1728x1117" => Ok((1728., 1117.)),
            "1920x1080" => Ok((1920., 1080.)),
            "2560x1440" => Ok((2560., 1440.)),
            _ => Err("unexpected review viewport".to_owned()),
        })
        .transpose()?;
    if viewport.is_some() && !bench {
        cases = ["lagoon", "studio", "tide", "harbor"]
            .into_iter()
            .flat_map(|layout| {
                ["table", "cards", "overview"].map(|view| format!("{layout}-{view}-fitcheck"))
            })
            .collect();
    }
    if let Ok(subset) = std::env::var("MARSA_REVIEW_CASES") {
        cases.retain(|case| subset.split(',').any(|wanted| wanted == case));
        if cases.is_empty() {
            return Err("unknown review cases".into());
        }
    }
    for case in cases {
        let count = match case.as_str() {
            "inventory" => 50_000,
            "one" => 1,
            "empty" => 0,
            _ if bench => 50_000,
            _ => 10,
        };
        let engine = match case.as_str() {
            "failed" => EngineState::Failed,
            "loading" => EngineState::Starting,
            "lagoon-notifications-stopped"
            | "tide-overview-stopped"
            | "stopped"
            | "harbor-stopped"
            | "studio-stopped"
            | "tide-stopped" => EngineState::Stopped,
            "paused" => EngineState::Paused,
            "idle" => EngineState::Idle,
            "stopping" => EngineState::Stopping,
            _ => EngineState::Ready,
        };
        let mut data = generate(count);
        if case == "long" || case.ends_with("-long") {
            data.containers[0].names = vec![
                "/atlas-api-integration-tests-internationalization-release-candidate-020".into(),
            ];
            data.containers[0].image =
                "example.org/engineering/platform/atlas-api:نسخة-تجريبية-2026.12.23".into();
        }
        let state = if case == "offline" {
            AppState::default()
        } else {
            snapshot(data, engine)
        };
        let (width, height) = match case.as_str() {
            "tide-notifications-failed"
            | "studio-notifications-large-text"
            | "harbor-overview-expanded-min"
            | "harbor-overview-min"
            | "studio-overview-min"
            | "lagoon-overview-min"
            | "tide-overview-min"
            | "tide-appearance-min"
            | "tide-style-menu"
            | "minimum"
            | "harbor-min"
            | "lagoon-min"
            | "studio-min"
            | "tide-min"
            | "onboarding-min"
            | "onboarding-colors-min"
            | "style-min"
            | "harbor-cards-min"
            | "studio-cards-min"
            | "tide-cards-min"
            | "lagoon-cards-min" => (960., 600.),
            "narrow" | "narrow-editor" => (1024., 700.),
            "medium" => (1280., 800.),
            "tide-fit" => (1340., 900.),
            "laptop" => (1512., 982.),
            "desktop" => (1728., 1117.),
            "wide" | "harbor-wide" | "harbor-summary" => (1920., 1080.),
            "large" => (2560., 1440.),
            _ => (1440., 900.),
        };
        let (width, height) = viewport.unwrap_or((width, height));
        let (handle, root, start) = app.update(|cx| -> Result<_, String> {
            // Bounds::centered clamps even hidden windows to the current display.
            let dimensions = size(px(width), px(height));
            let bounds = if viewport.is_some() {
                Bounds::new(Default::default(), dimensions)
            } else {
                Bounds::centered(None, dimensions, cx)
            };
            let options = WindowOptions {
                show: false,
                focus: false,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            direction::set_locale(Locale::EnglishUs, cx);
            let mut desktop = None;
            let start = Instant::now();
            let handle = cx
                .open_snapshot_window(options, |window, cx| {
                    let root = workspace(window, cx, state.clone());
                    desktop = Some(root.clone());
                    cx.new(|cx| Root::new(root, window, cx))
                })
                .map_err(|e| e.to_string())?;
            let root = desktop.ok_or("missing desktop")?;
            Ok((handle, root, start))
        })?;
        let mut variants = vec![("en-light", Locale::EnglishUs, Theme::Light)];
        if !bench {
            variants.extend([
                ("en-dark", Locale::EnglishUs, Theme::Dark),
                ("ar-light", Locale::Arabic, Theme::Light),
                ("ar-dark", Locale::Arabic, Theme::Dark),
            ]);
        }
        for (name, locale, theme) in variants {
            app.update(|cx| {
                cx.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
                    window.set_scale_factor(2.);
                    if PREVIEW && !bench {
                        window.dispatch_event(
                            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                                position: gpui::point(px(4.), px(4.)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    }
                    if PREVIEW {
                        use marsa_ui::tokens::workspace::Density;
                        workspace::set_density(
                            match case.as_str() {
                                "calm" => Density::Airy,
                                "developer" | "compact" => Density::Compact,
                                _ => Density::Comfortable,
                            },
                            cx,
                        );
                    }
                    direction::set_locale(locale, cx);
                    root.update(cx, |shell, cx| {
                        if case.ends_with("large-text") || case == "small-text" {
                            use marsa_ui::preferences::UiFontSize;
                            shell.display.ui_font_size = if case.ends_with("large-text") {
                                UiFontSize::ExtraLarge
                            } else {
                                UiFontSize::Small
                            };
                            shell.containers.update(cx, |view, cx| {
                                view.set_display_settings(shell.display, cx)
                            });
                        }
                        shell.appearance_preference = theme;
                        shell.locale = locale;
                        shell.collapsed = case == "collapsed" || case == "developer";
                        if let Some(route) = Route::WORKSPACE
                            .into_iter()
                            .chain(Route::SYSTEM)
                            .find(|r| format!("{r:?}") == case)
                        {
                            shell.route = route;
                        }
                        for (_, tabs) in SettingsTab::GROUPS {
                            for tab in tabs {
                                if case == format!("settings-{tab:?}") {
                                    shell.route = Route::Settings;
                                    shell.system.update(cx, |system, _| system.review_tab(*tab));
                                }
                            }
                        }
                        if case == "setup" {
                            shell.begin_setup(cx);
                        }
                        if case == "palette" {
                            shell.close_palette(window, cx);
                            shell.open_palette(window, cx);
                        }
                        if PREVIEW {
                            let mut o = marsa_ui::preferences::WorkspacePreferences::default();
                            o.language = if locale == Locale::Arabic {
                                Language::Arabic
                            } else {
                                Language::English
                            };
                            o.theme = theme;
                            if case.ends_with("-subtle") {
                                o.corners = PageCorners::Subtle;
                            } else if case.ends_with("-soft") {
                                o.corners = PageCorners::Soft;
                            }
                            o.select(if bench {
                                design(&std::env::var("MARSA_REVIEW_DESIGN").unwrap_or_default())
                            } else {
                                design(&case)
                            });
                            if case == "onboarding-studio" {
                                o.select(WorkspaceDesign::Studio);
                            }
                            if case == "style-lagoon" {
                                o.select(WorkspaceDesign::Lagoon);
                            }
                            if case == "style-tide" {
                                o.select(WorkspaceDesign::Tide);
                            }
                            if case == "expanded" || case.ends_with("-collapsed") || shell.collapsed
                            {
                                o.set_collapsed(case != "expanded");
                            }
                            if case == "harbor-summary" {
                                o.set_summary(true);
                            }
                            o.containers.cards = case.contains("-cards") || case == "cards";
                            o.containers.table_metrics = case.starts_with("harbor-metrics");
                            o.containers.stacked =
                                matches!(case.as_str(), "harbor-stacked" | "list" | "calm");
                            o.containers.flat =
                                matches!(case.as_str(), "harbor-flat" | "list" | "calm");
                            o.compact = case.ends_with("-compact")
                                || matches!(case.as_str(), "compact" | "developer");
                            o.show_id = matches!(
                                case.as_str(),
                                "developer" | "columns" | "harbor-metrics-id"
                            );
                            o.show_age = case != "columns";
                            o.show_ports = case != "columns";
                            o.accent = match case.as_str() {
                                "ocean" => AccentColor::Ocean,
                                "fern" => AccentColor::Fern,
                                "violet" => AccentColor::Violet,
                                _ => AccentColor::default(),
                            };
                            if case == "solid" {
                                o.style = marsa_ui::preferences::BackgroundStyle::Solid;
                            }
                            if case == "tint" {
                                o.style = marsa_ui::preferences::BackgroundStyle::Tint;
                            }
                            o.reverse_gradient =
                                matches!(case.as_str(), "reverse" | "custom-editor" | "custom");
                            o.soft_gradient = case == "soft";
                            if matches!(case.as_str(), "custom" | "custom-editor" | "reset") {
                                o.custom_accent = Some([30, 98, 240]);
                                o.background = Some([146, 104, 255]);
                            }
                            shell.editor = None;
                            if case.contains("-notifications") {
                                shell.notifications.review(&case);
                            }
                            if case.contains("-overview") || case.contains("-notifications") {
                                shell.route = Route::Overview;
                                o.overview = Default::default();
                                if case.contains("-expanded") {
                                    o.overview.hidden = 0;
                                }
                                if case.ends_with("-sampled") {
                                    o.overview.hidden = 63 ^ 4;
                                }
                                o.overview.monitoring = !case.ends_with("-paused");
                                o.overview.compact = case.ends_with("-compact");
                            }
                            shell.apply_options(o, window, cx);
                            if case.contains("-overview") || case.contains("-notifications") {
                                shell.review_overview(case.ends_with("-sampled"), cx);
                                shell.overview.resources_collapsed = case.ends_with("-folded");
                                if case.contains("-expanded") {
                                    shell.overview.details_open = true;
                                    shell.overview.ranking_open = true;
                                }
                                if case.ends_with("-settings") {
                                    shell.edit_overview(window, cx);
                                }
                            }
                            if case.starts_with("onboarding") || case.starts_with("style-") {
                                shell.select_style(case.starts_with("onboarding"), window, cx);
                                if case.starts_with("onboarding-colors") {
                                    shell.style_personalize(window, cx);
                                }
                            }
                            if case == "calm" {
                                workspace::set_density(
                                    marsa_ui::tokens::workspace::Density::Airy,
                                    cx,
                                );
                            }
                            if matches!(
                                case.as_str(),
                                "appearance"
                                    | "lagoon-style-menu"
                                    | "studio-style-menu"
                                    | "tide-style-menu"
                                    | "harbor-style-menu"
                                    | "harbor-appearance"
                                    | "harbor-cards-appearance"
                                    | "studio-appearance"
                                    | "tide-appearance"
                                    | "tide-layout"
                                    | "harbor-layout"
                                    | "studio-layout"
                                    | "lagoon-layout"
                                    | "tide-appearance-min"
                                    | "harbor-appearance-large-text"
                                    | "reset"
                                    | "custom-editor"
                                    | "narrow-editor"
                                    | "invalid"
                            ) {
                                shell.edit_appearance(window, cx);
                                if case == "invalid"
                                    && let Some(editor) = &shell.editor
                                {
                                    editor.inputs[0]
                                        .update(cx, |v, cx| v.set_value("#12", window, cx));
                                }
                            }
                        }
                        shell.sync_appearance(window, cx);
                        shell.containers.update(cx, |view, cx| {
                            view.review_state(
                                state.clone(),
                                if case.contains("-cards-min") {
                                    "cards"
                                } else if case == "switch" || case == "harbor-cards-hidden" {
                                    "hidden"
                                } else if case == "harbor-cards-pending" {
                                    "pending"
                                } else {
                                    &case
                                },
                                window,
                                cx,
                            )
                        });
                        cx.notify();
                    });
                    window.refresh();
                    window.draw(cx).clear(cx);
                    if bench {
                        println!("first,{}", start.elapsed().as_micros());
                        for i in 1..=30 {
                            let now = Instant::now();
                            root.read(cx).containers.read(cx).review_scroll(i * 1100);
                            window.refresh();
                            let draw = Instant::now();
                            window.draw(cx).clear(cx);
                            let elapsed = draw.elapsed().as_micros();
                            let input = now.elapsed().as_micros();
                            let read = Instant::now();
                            window.render_snapshot().map_err(|e| e.to_string())?;
                            println!("shell,{i},{elapsed},{input},{}", read.elapsed().as_micros());
                        }
                        for phase in [
                            "collapse",
                            "expand",
                            "theme",
                            "language",
                            "search",
                            "filter",
                            "single",
                            "all",
                            "customize",
                            "resize-request",
                        ] {
                            let now = Instant::now();
                            root.update(cx, |shell, cx| {
                                match phase {
                                    "customize" if PREVIEW => {
                                        shell.edit_appearance(window, cx);
                                        let mut next = shell.options;
                                        next.custom_accent = Some([42, 51, 213]);
                                        next.background = Some([40, 140, 182]);
                                        shell.apply_options(next, window, cx);
                                    }
                                    "customize" => return,
                                    "resize-request" => window.resize(size(px(1024.), px(700.))),
                                    "collapse" | "expand" => shell.collapsed = phase == "collapse",
                                    "theme" => shell.appearance_preference = Theme::Dark,
                                    "language" => {
                                        shell.locale = Locale::Arabic;
                                        direction::set_locale(shell.locale, cx);
                                    }
                                    _ => shell
                                        .containers
                                        .update(cx, |view, cx| view.review_edit(phase, window, cx)),
                                }
                                cx.notify();
                            });
                            window.refresh();
                            window.draw(cx).clear(cx);
                            println!("{phase},{}", now.elapsed().as_micros());
                        }
                        return Ok(());
                    }
                    window.refresh();
                    window.draw(cx).clear(cx);
                    if PREVIEW && case.ends_with("-toolbar") {
                        let shell = root.read(cx);
                        if shell.controls_layout
                            != Some((locale, window.viewport_size().width, shell.collapsed))
                        {
                            return Err(format!(
                                "{case}-{name}: native controls did not follow the locale"
                            ));
                        }
                        pointer("brand", locale, window, cx);
                        pointer("toggle-hover", locale, window, cx);
                    } else if PREVIEW && case == "tide-fit" {
                        pointer("route-hover", locale, window, cx);
                    } else if PREVIEW && case.ends_with("-layout") {
                        pointer(&case, locale, window, cx);
                    } else if PREVIEW && case.contains("-notifications") {
                        pointer("open-bell", locale, window, cx);
                    } else if PREVIEW && case.ends_with("-engine") {
                        pointer("navigation-engine", locale, window, cx);
                    } else if PREVIEW && case.ends_with("-style-menu") {
                        if marsa_ui::gpui_component::Theme::global(cx).radius != px(14.) {
                            return Err(format!(
                                "{case}-{name}: menu radius differs from controls"
                            ));
                        }
                        pointer("style-trigger", locale, window, cx);
                    } else if PREVIEW
                        && matches!(
                            case.as_str(),
                            "menu"
                                | "view-options"
                                | "harbor-cards-menu"
                                | "hover"
                                | "context"
                                | "advanced"
                                | "lagoon-running"
                                | "studio-running"
                                | "reset"
                        )
                    {
                        pointer(&case, locale, window, cx);
                    }
                    Ok(())
                })
            })
            .map_err(|e| e.to_string())??;
            if bench {
                break;
            }
            // PopupMenu defers focus and mount until the pointer dispatch unwinds.
            app.update(|cx| {
                cx.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
                    window.draw(cx).clear(cx);
                    window.draw(cx).clear(cx);
                    #[cfg(feature = "design-preview")]
                    if case.ends_with("-running") {
                        root.read(cx).containers.read(cx).assert_running_filter();
                    }
                    if PREVIEW
                        && case.ends_with("-layout")
                        && !root
                            .read(cx)
                            .editor
                            .as_ref()
                            .is_some_and(|edit| edit.show_layout)
                    {
                        return Err(format!(
                            "{case}-{name}: Appearance did not switch to Layout"
                        ));
                    }
                    if PREVIEW
                        && case.ends_with("-toolbar")
                        && window
                            .context_stack()
                            .iter()
                            .any(|key| key.contains("PopupMenu"))
                    {
                        return Err(format!("{case}-{name}: brand opened an environment menu"));
                    }
                    if PREVIEW
                        && (case.ends_with("-engine") || case.ends_with("-style-menu"))
                        && !window
                            .context_stack()
                            .iter()
                            .any(|key| key.contains("PopupMenu"))
                    {
                        return Err(format!("{case}-{name}: dropdown did not open"));
                    }
                    if case == "reset" {
                        let shell = root.read(cx);
                        assert!(shell.editor.is_some());
                        assert!(
                            shell.options.custom_accent.is_none()
                                && shell.options.background.is_none()
                        );
                        assert_eq!(shell.options.theme, Theme::System);
                        assert_eq!(shell.locale, locale);
                    }
                    if PREVIEW && case.ends_with("-notifications-warnings") {
                        pointer("notifications-warnings", locale, window, cx);
                        window.draw(cx).clear(cx);
                        if root.read(cx).notifications.filter != notifications::Filter::Warnings {
                            return Err(format!("{case}-{name}: filter did not select warnings"));
                        }
                    }
                    let pixels = window.render_snapshot().map_err(|e| e.to_string())?;
                    // Sample the four edges of each command face. A compact
                    // icon or translated name must not change the hit region.
                    // Positions are in logical pixels at the 1440 × 900 fixture size.
                    // Each tuple locates the commands, panel inset and projects inset.
                    let positions = match case.as_str() {
                        "studio-overview" => Some((96., 348., (320., 654.))),
                        "harbor-overview" => Some((98., 342., (320., 565.))),
                        "lagoon-overview" => Some((122., 382., (320., 605.))),
                        "tide-overview" => Some((146., 398., (680., 398.))),
                        _ => None,
                    };
                    if let Some((y, inset, (project_x, project_y))) = positions.filter(|_| PREVIEW)
                    {
                        let scale = pixels.width() as f32 / width;
                        let at = |end: f32, y: f32| {
                            let x = (end * scale) as u32;
                            let x = if locale == Locale::Arabic {
                                x
                            } else {
                                pixels.width() - 1 - x
                            };
                            pixels.get_pixel(x, (y * scale) as u32)
                        };
                        // Check inside the padding rather than sampling text, chart
                        // pixels or the coloured project rows in a Tide panel.
                        let usage = at(200., inset);
                        if at(width - 320., inset) != usage
                            || at(width - project_x, project_y) != usage
                        {
                            return Err(format!("{case}-{name}: mismatched Overview panels"));
                        }
                        let surface = at(24., y);
                        for center in [52_f32, 100., 148.] {
                            for (dx, dy) in [(1_f32, 0_f32), (-1., 0.), (0., 1.), (0., -1.)] {
                                let edge = |r: f32| at(center + dx * r, y + dy * r);
                                if edge(19.) == surface || edge(21.) != surface {
                                    return Err(format!(
                                        "{case}-{name}: inconsistent command size at {center}"
                                    ));
                                }
                            }
                        }
                    }
                    // The native thumb must occupy the 16 px track inside the
                    // logical page inset at both regular and minimum widths.
                    if PREVIEW && case.contains("-overview-expanded") {
                        let scale = pixels.width() as f32 / width;
                        let at = |distance: f32| {
                            let x = ((8. + distance) * scale) as u32;
                            let x = if locale == Locale::Arabic {
                                x
                            } else {
                                pixels.width() - 1 - x
                            };
                            pixels.get_pixel(x, (170. * scale) as u32)
                        };
                        if at(7.) == at(14.) || at(14.) != at(21.) {
                            return Err(format!("{case}-{name}: scrollbar outside the page inset"));
                        }
                    }
                    if PREVIEW
                        && matches!(
                            case.split_once('-').unwrap_or((&case, "")),
                            (
                                "studio" | "harbor" | "tide" | "lagoon",
                                "" | "subtle" | "soft"
                            )
                        )
                    {
                        // Sample the diagonal of the bottom trailing corner. All
                        // four pages end 8 logical pixels inside the frame.
                        let scale = pixels.width() as f32 / width;
                        let sample = |inset: f32| {
                            let d = ((8. + inset) * scale) as u32;
                            let x = if locale == Locale::Arabic {
                                d
                            } else {
                                pixels.width() - 1 - d
                            };
                            pixels.get_pixel(x, pixels.height() - 1 - d)
                        };
                        let inside = [2., 5.5, 9.].map(|d| sample(d) == sample(12.5));
                        let expected = if case.ends_with("-subtle") {
                            [false, true, true]
                        } else if case.ends_with("-soft") {
                            [false, false, false]
                        } else {
                            [false, false, true]
                        };
                        if inside != expected {
                            return Err(format!(
                                "{case}-{name}: unexpected sheet corner {inside:?}"
                            ));
                        }
                    }
                    #[cfg(feature = "design-preview")]
                    if viewport.is_some() {
                        assert_eq!(
                            pixels.dimensions(),
                            ((width * 2.) as u32, (height * 2.) as u32)
                        );
                        let shell = root.read(cx);
                        assert_eq!(shell.options.design, design(&case));
                        if case.contains("-overview") {
                            assert_eq!(shell.route, Route::Overview);
                        } else {
                            shell
                                .containers
                                .read(cx)
                                .assert_cards(case.contains("-cards"));
                        }
                    }
                    println!("{case},{name},{},{}", pixels.width(), pixels.height());
                    pixels
                        .save(folder.join(format!("{case}-{name}.png")))
                        .map_err(|e| e.to_string())?;
                    if PREVIEW && case == "studio-overview" {
                        // Work upwards so opening a section never moves the next
                        // pointer target. All positions are logical, including RTL.
                        pointer("overview-ranking", locale, window, cx);
                        assert!(root.read(cx).overview.ranking_open);
                        pointer("overview-resources", locale, window, cx);
                        assert!(root.read(cx).overview.resources_collapsed);
                        pointer("overview-resources", locale, window, cx);
                        assert!(!root.read(cx).overview.resources_collapsed);
                        pointer("overview-details", locale, window, cx);
                        assert!(root.read(cx).overview.details_open);
                        pointer("overview-details", locale, window, cx);
                        assert!(!root.read(cx).overview.details_open);
                    }
                    if PREVIEW && matches!(case.as_str(), "tide-fit" | "tide") {
                        for (target, route) in [
                            ("first-route", Route::Overview),
                            ("last-route", Route::Settings),
                            ("inventory-route", Route::Containers),
                        ] {
                            pointer(target, locale, window, cx);
                            assert_eq!(
                                root.read(cx).route,
                                route,
                                "{case}-{name}: clipped {target}"
                            );
                            window.draw(cx).clear(cx);
                        }
                    }
                    if PREVIEW && case.ends_with("-style-menu") {
                        let previous = root.read(cx).options;
                        let mut expected = previous;
                        if previous.design == WorkspaceDesign::Lagoon {
                            press("down", window, cx)?;
                            press("down", window, cx)?;
                            press("enter", window, cx)?;
                            expected.select(WorkspaceDesign::Studio);
                        } else {
                            pointer("first-style", locale, window, cx);
                            expected.select(WorkspaceDesign::Lagoon);
                        }
                        assert_eq!(root.read(cx).options, expected, "{case}-{name}");
                        assert!(root.read(cx).editor.is_some());
                        assert!(!root.read(cx).selecting_style());
                    }
                    if PREVIEW && case.ends_with("-layout") {
                        let previous = root.read(cx).options;
                        for (target, corners) in [
                            ("corners-subtle", PageCorners::Subtle),
                            ("corners-soft", PageCorners::Soft),
                        ] {
                            pointer(target, locale, window, cx);
                            if root.read(cx).options.corners != corners {
                                return Err(format!("{case}-{name}: {target} did not preview"));
                            }
                        }
                        press("escape", window, cx)?;
                        assert_eq!(root.read(cx).options, previous);
                    }
                    if PREVIEW
                        && matches!(
                            case.as_str(),
                            "onboarding" | "style-selector" | "style-min" | "onboarding-min"
                        )
                    {
                        assert!(root.read(cx).selecting_style());
                        press("2", window, cx)?;
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Studio);
                        press("up", window, cx)?;
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Lagoon);
                        press("down", window, cx)?;
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Studio);
                        press("escape", window, cx)?;
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Harbor);
                        assert!(!root.read(cx).selecting_style());
                    }
                    if PREVIEW && case == "switch" {
                        root.read(cx).focus.clone().focus(window, cx);
                        window.draw(cx).clear(cx);
                        press("cmd-alt-s", window, cx)?;
                        assert!(root.read(cx).selecting_style());
                        press("2", window, cx)?;
                        press("cmd-enter", window, cx)?;
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Studio);
                        assert!(root.read(cx).editor.is_none());
                        root.read(cx).containers.read(cx).assert_context();
                        window.draw(cx).clear(cx);
                        let frame = window.render_snapshot().map_err(|e| e.to_string())?;
                        frame
                            .save(folder.join(format!("switched-{name}.png")))
                            .map_err(|e| e.to_string())?;
                    }
                    if PREVIEW && case == "sample" {
                        let o = root.read(cx).options;
                        let sample = workspace::layouts::fixture().ok_or("fixture missing")?;
                        assert_eq!(o.design, sample.id);
                        assert_eq!(root.read(cx).locale, locale);
                        assert_eq!(o.theme, theme);
                        assert!(workspace::policy(cx).tabs);
                        root.update(cx, |shell, cx| {
                            let mut next = o;
                            next.select(WorkspaceDesign::Harbor);
                            shell.apply_options(next, window, cx);
                        });
                        window.draw(cx).clear(cx);
                        assert_eq!(root.read(cx).options.design, WorkspaceDesign::Harbor);
                    }
                    if PREVIEW
                        && matches!(
                            case.as_str(),
                            "harbor-min"
                                | "studio-min"
                                | "lagoon-min"
                                | "tide-min"
                                | "tide-large-text"
                        )
                    {
                        // Forced icon mode must never overwrite the saved preference.
                        let saved = root.read(cx).options;
                        root.read(cx).focus.clone().focus(window, cx);
                        window.draw(cx).clear(cx);
                        press("cmd-b", window, cx)?;
                        if root.read(cx).options != saved {
                            return Err(format!(
                                "{case}-{name}: shortcut changed hidden label preference"
                            ));
                        }
                        pointer("toggle-labels", locale, window, cx);
                        if root.read(cx).options != saved {
                            return Err(format!(
                                "{case}-{name}: constrained toggle changed preference"
                            ));
                        }
                    }
                    if PREVIEW && case.ends_with("-toolbar") {
                        for _ in 0..2 {
                            for target in ["command-start", "command-end"] {
                                pointer(target, locale, window, cx);
                                if !root.read(cx).palette_open {
                                    return Err(format!("{case}-{name}: search misses {target}"));
                                }
                                press("escape", window, cx)?;
                                window.draw(cx).clear(cx);
                            }
                            let start = root.read(cx).collapsed;
                            pointer("toggle-labels", locale, window, cx);
                            if start == root.read(cx).collapsed {
                                return Err(format!("{case}-{name}: navigation toggle missed"));
                            }
                        }
                        pointer("open-styles", locale, window, cx);
                        if !root.read(cx).selecting_style() {
                            return Err(format!("{case}-{name}: toolbar did not open styles"));
                        }
                        press("escape", window, cx)?;
                        pointer("open-inspector", locale, window, cx);
                        if root.read(cx).editor.is_none() || root.read(cx).selecting_style() {
                            return Err(format!("{case}-{name}: toolbar did not open Appearance"));
                        }
                        press("escape", window, cx)?;
                    }
                    if PREVIEW && case == "appearance" {
                        // Both hit areas stay put as checkmarks appear and disappear.
                        for (target, reverse, soft) in [
                            ("soft-toggle", false, true),
                            ("reverse-toggle", true, true),
                            ("soft-toggle", true, false),
                            ("reverse-toggle", false, false),
                        ] {
                            pointer(target, locale, window, cx);
                            let o = root.read(cx).options;
                            assert_eq!((o.reverse_gradient, o.soft_gradient), (reverse, soft));
                        }
                        root.update(cx, |shell, cx| shell.focus_reverse(window, cx));
                        window.draw(cx).clear(cx);
                        press("space", window, cx)?;
                        assert!(root.read(cx).options.reverse_gradient);
                        window.draw(cx).clear(cx);
                        press("tab", window, cx)?;
                        window.draw(cx).clear(cx);
                        press("space", window, cx)?;
                        assert!(root.read(cx).options.soft_gradient);
                        press("cmd-enter", window, cx)?;
                        assert!(root.read(cx).editor.is_none());
                        assert!(
                            root.read(cx).options.reverse_gradient
                                && root.read(cx).options.soft_gradient
                        );
                    }
                    if PREVIEW && case.contains("-notifications") {
                        if !root.read(cx).notifications.open || root.read(cx).notifications.unseen {
                            return Err(format!(
                                "{case}-{name}: bell did not open and acknowledge warnings"
                            ));
                        }
                        if case.ends_with("-notifications-commands") {
                            assert!(
                                root.read(cx).notifications.filter
                                    == notifications::Filter::Containers
                            );
                            pointer("notifications-all", locale, window, cx);
                            window.draw(cx).clear(cx);
                            assert!(
                                root.read(cx).notifications.filter == notifications::Filter::All
                            );
                        }
                        if case.ends_with("-notifications") {
                            for (action, warnings) in [
                                ("notifications-warnings", true),
                                ("notifications-all", false),
                            ] {
                                pointer(action, locale, window, cx);
                                window.draw(cx).clear(cx);
                                if (root.read(cx).notifications.filter
                                    == notifications::Filter::Warnings)
                                    != warnings
                                {
                                    return Err(format!(
                                        "{case}-{name}: notification filter missed"
                                    ));
                                }
                            }
                        }
                        if case.ends_with("-notifications-warnings") {
                            pointer("notifications-activity", locale, window, cx);
                            window.draw(cx).clear(cx);
                            if root.read(cx).route != Route::Activity {
                                return Err(format!("{case}-{name}: missed Open Activity"));
                            }
                        } else {
                            press("escape", window, cx)?;
                            window.draw(cx).clear(cx);
                        }
                        if root.read(cx).notifications.open {
                            return Err(format!(
                                "{case}-{name}: Escape did not dismiss notifications"
                            ));
                        }
                    }
                    if PREVIEW && case == "harbor-engine" {
                        pointer("manage-environments", locale, window, cx);
                        window.draw(cx).clear(cx);
                        if root.read(cx).route != Route::Settings {
                            return Err(format!("{case}-{name}: missed Manage environments"));
                        }
                        root.update(cx, |shell, cx| shell.navigate(Route::Containers, cx));
                    }
                    if PREVIEW && case == "view-options" {
                        pointer("choose-cards", locale, window, cx);
                    }
                    if PREVIEW
                        && ((case.ends_with("-engine") && case != "harbor-engine")
                            || matches!(
                                case.as_str(),
                                "menu" | "context" | "advanced" | "harbor-cards-menu"
                            ))
                    {
                        press("escape", window, cx)?;
                    }
                    if case == "confirm" || case == "create" {
                        use marsa_ui::gpui_component::WindowExt as _;
                        assert!(window.has_active_dialog(cx));
                        if PREVIEW {
                            root.update(cx, |shell, cx| shell.select_style(false, window, cx));
                            assert!(
                                !root.read(cx).selecting_style() && window.has_active_dialog(cx)
                            );
                        }
                        window.dispatch_keystroke(
                            gpui::Keystroke::parse("escape").map_err(|e| e.to_string())?,
                            cx,
                        );
                        window.draw(cx).clear(cx);
                        assert!(!window.has_active_dialog(cx));
                    }
                    Ok(())
                })
            })
            .map_err(|e| e.to_string())??;
            if PREVIEW && case.ends_with("-style-menu") {
                // The popup delivers its dismissal after the selection event.
                app.update(|cx| {
                    cx.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
                        window.draw(cx).clear(cx);
                        assert!(
                            !window
                                .context_stack()
                                .iter()
                                .any(|key| key.contains("PopupMenu"))
                        );
                        press("escape", window, cx)?;
                        assert!(root.read(cx).editor.is_none());
                        assert_eq!(root.read(cx).options.design, design(&case));
                        Ok(())
                    })
                })
                .map_err(|e| e.to_string())??;
            }
            #[cfg(feature = "design-preview")]
            if case == "view-options" {
                app.update(|cx| root.read(cx).containers.read(cx).assert_cards(true));
            }
        }
        app.update(|cx| {
            cx.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
                #[cfg(feature = "design-preview")]
                if case == "matching" {
                    root.read(cx).containers.read(cx).assert_project_health();
                }
                if case == "invalid" && PREVIEW {
                    assert!(root.read(cx).editor.as_ref().is_some_and(|e| e.invalid(cx)));
                }
                #[cfg(feature = "design-preview")]
                if case.ends_with("-overview") {
                    root.update(cx, |d, cx| {
                        d.open_container_filter(
                            crate::screens::containers::StatusFilter::Running,
                            window,
                            cx,
                        )
                    });
                    window.draw(cx).clear(cx);
                    assert_eq!(root.read(cx).route, Route::Containers);
                    root.read(cx).containers.read(cx).assert_running_filter();
                }
                if case == "harbor-overview-settings" && PREVIEW {
                    let original = root.read(cx).options;
                    root.update(cx, |d, cx| {
                        let mut changed = original;
                        changed.overview.order.swap(0, 4);
                        changed.overview.hidden = 4;
                        changed.overview.wide = 16;
                        changed.overview.seconds = 15;
                        changed.overview.monitoring = false;
                        changed.overview.toggle_pin(100);
                        d.apply_options(changed, window, cx);
                    });
                    window.draw(cx).clear(cx);
                    root.update(cx, |d, cx| d.dismiss_editor(false, window, cx));
                    assert_eq!(root.read(cx).options, original);
                }
                if case == "main" && PREVIEW && !bench {
                    root.read(cx).focus.clone().focus(window, cx);
                    window.draw(cx).clear(cx);
                    press("cmd-alt-a", window, cx)?;
                    assert!(root.read(cx).editor.is_some());
                    let original = root.read(cx).palette;
                    root.update(cx, |shell, cx| {
                        let mut next = shell.options;
                        next.select(WorkspaceDesign::Studio);
                        next.custom_accent = Some([0; 3]);
                        next.language = Language::English;
                        next.theme = Theme::Light;
                        next.compact = true;
                        shell.apply_options(next, window, cx);
                    });
                    assert_ne!(root.read(cx).palette, original);
                    press("escape", window, cx)?;
                    assert!(root.read(cx).editor.is_none());
                    assert_eq!(root.read(cx).palette, original);
                    assert_eq!(root.read(cx).options.design, WorkspaceDesign::Lagoon);
                    assert_eq!(root.read(cx).locale, Locale::Arabic);
                    let was_collapsed = root.read(cx).collapsed;
                    press("cmd-b", window, cx)?;
                    assert_ne!(root.read(cx).collapsed, was_collapsed);
                    press("cmd-b", window, cx)?;
                    assert_eq!(root.read(cx).collapsed, was_collapsed);
                    press("cmd-f", window, cx)?;
                    let input = window.focused(cx).ok_or("missing search focus")?;
                    assert_ne!(input, root.read(cx).focus);
                    press("cmd-k", window, cx)?;
                    assert!(root.read(cx).palette_open);
                    press("escape", window, cx)?;
                    assert!(!root.read(cx).palette_open);
                    assert_eq!(window.focused(cx), Some(input));
                    root.read(cx)
                        .containers
                        .clone()
                        .update(cx, |view, cx| view.review_range(cx));
                    press("cmd-6", window, cx)?;
                    assert_eq!(root.read(cx).route, Route::Disk);
                    press("cmd-1", window, cx)?;
                    assert_eq!(root.read(cx).route, Route::Containers);
                    root.read(cx).containers.read(cx).assert_context();
                }
                window.remove_window();
                Ok(())
            })
        })
        .map_err(|e| e.to_string())??;
        if !bench {
            // Let AppKit release closed snapshots between cases. A synchronous
            // loop can retain autoreleased native objects across the gallery.
            let weak = root.downgrade();
            drop(root);
            app.background_executor()
                .timer(std::time::Duration::from_millis(10))
                .await;
            app.update(|cx| assert!(cx.windows().is_empty()));
            assert!(weak.upgrade().is_none(), "retained desktop after {case}");
        }
    }
    Ok(())
}

fn press(key: &'static str, window: &mut Window, cx: &mut App) -> Result<(), String> {
    let keystroke = gpui::Keystroke::parse(key).map_err(|e| e.to_string())?;
    window.dispatch_keystroke(keystroke.clone(), cx);
    window.dispatch_event(
        gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
        cx,
    );
    window.draw(cx).clear(cx);
    Ok(())
}

fn pointer(case: &str, locale: Locale, window: &mut Window, cx: &mut App) {
    use gpui::{MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, point};
    let x = if locale == Locale::Arabic {
        316.
    } else {
        1124.
    };
    let logical = |x: f32, y: f32| {
        point(
            px(if locale == Locale::Arabic {
                f32::from(window.viewport_size().width) - x
            } else {
                x
            }),
            px(y),
        )
    };
    let options = workspace::columns(cx).0;
    let style = workspace::layouts::layout(options.design);
    let y = if style.horizontal { 86. } else { 36. };
    let end = f32::from(window.viewport_size().width) - 24.;
    let position = match case {
        "overview-ranking" => logical(805., 368.),
        "overview-resources" => logical(end - 28., 238.),
        "overview-details" => logical(end - 44., 168.),
        "route-hover" => logical(274., 33.),
        "first-route" => logical(249., 33.),
        "inventory-route" => logical(365., 33.),
        "last-route" => logical(f32::from(window.viewport_size().width) - 126., 33.),
        // In either direction, the same point must collapse and expand navigation.
        "navigation-engine" | "toggle-hover" | "toggle-labels" if style.horizontal => {
            let inset = 36.;
            let offset = if case == "navigation-engine" { 48. } else { 0. };
            logical(
                f32::from(window.viewport_size().width) - inset - offset,
                33.,
            )
        }
        "navigation-engine" | "toggle-hover" | "toggle-labels" => {
            let offset = if case == "navigation-engine" { 44. } else { 0. };
            let padding = 8.;
            logical(
                41. + padding,
                f32::from(window.viewport_size().height) - 36. - padding - offset,
            )
        }
        "notifications-warnings" => logical(end - 110., y + 113.),
        "notifications-all" => logical(end - 305., y + 113.),
        "notifications-activity" => logical(end - 205., y + 315.),
        "manage-environments" => logical(100., f32::from(window.viewport_size().height) - 135.),
        "open-bell" => logical(end - 20., y),
        "open-styles" => logical(end - 116., y),
        "open-inspector" => logical(end - 68., y),
        // Hit the chevron as well as the name and thumbnail within the same row.
        "style-trigger" => {
            let inset = match options.design {
                WorkspaceDesign::Studio | WorkspaceDesign::Harbor => 45.,
                WorkspaceDesign::Tide => 180.,
                _ => 295.,
            };
            logical(f32::from(window.viewport_size().width) - inset, y + 140.)
        }
        "first-style" => logical(f32::from(window.viewport_size().width) - 180., y + 215.),
        "command-start" | "command-end" => {
            let body = if style.horizontal {
                8.
            } else {
                let rail = if options.collapsed { 82. } else { 232. };
                rail + 8.
            };
            logical(body + if case == "command-start" { 18. } else { 318. }, y)
        }
        "brand" if style.horizontal => {
            logical(if locale == Locale::Arabic { 48. } else { 124. }, 33.)
        }
        "tide-layout" => logical(1330., 283.),
        "harbor-layout" | "studio-layout" | "lagoon-layout" => logical(1330., 235.),
        "corners-subtle" => logical(1138., y + 354.),
        "corners-soft" => logical(1354., y + 354.),
        "brand" => logical(48., 100.),
        "lagoon-running" => logical(1290., 420.),
        "studio-running" => logical(440., 142.),
        "choose-cards" => logical(1075., 242.),
        "view-options" => logical(1060., 176.),
        "harbor-cards-menu" => logical(438., 289.),
        "reset" => logical(1390., 112.),
        "reverse-toggle" => logical(1162., 740.),
        "soft-toggle" => logical(1318., 740.),
        "advanced" => point(
            px(if locale == Locale::Arabic { 860. } else { 580. }),
            px(176.),
        ),
        "resource-row" => logical(720., 430.),
        "context" => point(px(728.), px(316.)),
        _ => point(px(x), px(316.)),
    };
    let button = if matches!(case, "context" | "harbor-cards-menu") {
        gpui::MouseButton::Right
    } else {
        gpui::MouseButton::Left
    };
    window.dispatch_event(
        PlatformInput::MouseMove(MouseMoveEvent {
            position,
            ..Default::default()
        }),
        cx,
    );
    window.draw(cx).clear(cx);
    if !matches!(case, "hover" | "toggle-hover" | "route-hover") {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx).clear(cx);
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button,
                click_count: 1,
                ..Default::default()
            }),
            cx,
        );
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
    }
}

// Scripted input belongs only to the isolated, service-free qualification window.
fn tour(window: &mut Window, cx: &mut Context<Desktop>) {
    window.activate_window();
    cx.spawn_in(window, async move |weak, cx| {
        let controls = std::env::var("MARSA_REVIEW_TOUR").as_deref() == Ok("controls");
        let steps: &[&str] = if controls {
            &[
                "cmd-b",
                "cmd-b",
                "cmd-alt-a",
                "escape",
                "cmd-alt-s",
                "escape",
            ]
        } else {
            &[
                "onboarding",
                "1",
                "3",
                "4",
                "colors",
                "colors",
                "cmd-enter",
                "cmd-f",
                "search",
                "select",
                "filter",
                "cmd-alt-a",
                "styles",
                "2",
                "cmd-enter",
                "cards",
                "clear",
                "table",
                "rail",
                "editor",
                "ocean",
                "dark",
                "arabic",
                "compact",
                "gradient",
                "cmd-enter",
                "editor",
                "reset",
                "escape",
            ]
        };
        for &step in steps {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(1250))
                .await;
            println!("tour,{step}");
            if cx
                .update(|window, cx| {
                    window.refresh();
                    match step {
                        "cmd-b" | "cmd-alt-s" | "cmd-alt-a" | "cmd-enter" | "escape" | "cmd-f"
                        | "1" | "2" | "3" | "4" => {
                            if let Err(e) = press(step, window, cx) {
                                eprintln!("{e}");
                            }
                        }
                        _ => {
                            let _ = weak.update(cx, |shell, cx| {
                                let mut o = shell.current_options(cx);
                                match step {
                                    "onboarding" => shell.select_style(true, window, cx),
                                    "styles" => shell.select_style(false, window, cx),
                                    "colors" => shell.style_personalize(window, cx),
                                    "rail" => shell.toggle_navigation(window, cx),
                                    "editor" => shell.edit_appearance(window, cx),
                                    "table" | "cards" => {
                                        o.containers.cards = step == "cards";
                                        shell.apply_options(o, window, cx);
                                    }
                                    "ocean" | "dark" | "arabic" | "compact" | "gradient"
                                    | "reset" => {
                                        match step {
                                            "ocean" => o.accent = AccentColor::Ocean,
                                            "dark" => o.theme = Theme::Dark,
                                            "arabic" => o.language = Language::Arabic,
                                            "compact" => o.compact = true,
                                            "gradient" => {
                                                o.reverse_gradient = true;
                                                o.soft_gradient = true;
                                            }
                                            _ => {
                                                let language = o.language;
                                                o = Default::default();
                                                o.language = language;
                                            }
                                        }
                                        shell.apply_options(o, window, cx);
                                    }
                                    "search" | "select" | "filter" => {
                                        shell.containers.update(cx, |view, cx| match step {
                                            "search" => view.review_edit("diagnose", window, cx),
                                            "select" => view.review_edit("single", window, cx),
                                            _ => view.review_state(
                                                shell.state.clone(),
                                                "hidden",
                                                window,
                                                cx,
                                            ),
                                        })
                                    }
                                    _ => shell.containers.update(cx, |v, cx| {
                                        v.review_state(shell.state.clone(), step, window, cx)
                                    }),
                                }
                                cx.notify();
                            });
                        }
                    }
                    if controls {
                        let _ = weak.update(cx, |shell, cx| {
                            println!(
                                "controls,{step},collapsed={},appearance={},selector={}",
                                shell.collapsed,
                                shell.editor.is_some(),
                                shell.selecting_style()
                            );
                            cx.notify();
                        });
                        window.refresh();
                    }
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

/// Discovery publishes an empty list before providers answer. Keep the startup
/// selection until the requested socket appears, then let the user take over.
#[cfg(feature = "design-preview")]
pub(super) fn initial_match<T>(
    socket: &mut Option<String>,
    mut items: impl Iterator<Item = T>,
    path: impl Fn(&T) -> Option<&std::path::Path>,
) -> Option<T> {
    let target = std::path::Path::new(socket.as_ref()?);
    let item = items.find(|item| path(item) == Some(target))?;
    *socket = None;
    Some(item)
}

#[cfg(all(test, feature = "design-preview"))]
#[test]
fn initial_socket_survives_empty_and_unrelated_inventory() {
    let mut socket = Some("/docker.sock".to_owned());
    let mut resolve = |items: Vec<&'static str>| {
        initial_match(&mut socket, items.into_iter(), |s| {
            Some(std::path::Path::new(*s))
        })
    };
    assert_eq!(resolve(vec![]), None);
    assert_eq!(resolve(vec!["/other.sock"]), None);
    assert_eq!(
        resolve(vec!["/other.sock", "/docker.sock"]),
        Some("/docker.sock")
    );
    assert_eq!(resolve(vec!["/docker.sock"]), None);
}
