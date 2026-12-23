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

pub(crate) fn workspace(window: &mut Window, cx: &mut App, state: AppState) -> Entity<Desktop> {
    bind_keys(cx);
    cx.new(|cx| {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut shell = Desktop::compose(window, Locale::EnglishUs, None, focus, cx);
        shell.route = Route::Containers;
        shell.state = state.clone();
        shell
            .containers
            .update(cx, |view, cx| view.review_state(state, "main", window, cx));
        shell
    })
}

pub(crate) fn capture(
    cx: &mut App,
    generate: impl Fn(usize) -> DockerInventory,
) -> Result<(), String> {
    let folder =
        PathBuf::from(std::env::var_os("MARSA_CAPTURE_DIR").ok_or("capture directory required")?);
    let bench = std::env::var("MARSA_REVIEW").as_deref() == Ok("bench");
    let mut cases = vec!["main".to_string()];
    if !bench {
        cases.extend(
            [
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
    for case in cases {
        let count = match case.as_str() {
            "one" => 1,
            "empty" => 0,
            _ if bench => 50_000,
            _ => 10,
        };
        let engine = match case.as_str() {
            "failed" => EngineState::Failed,
            "loading" => EngineState::Starting,
            "stopped" => EngineState::Stopped,
            "stopping" => EngineState::Stopping,
            _ => EngineState::Ready,
        };
        let mut data = generate(count);
        if case == "long" {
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
            "minimum" => (960., 600.),
            "narrow" => (1024., 700.),
            "medium" => (1280., 800.),
            "laptop" => (1512., 982.),
            "desktop" => (1728., 1117.),
            "wide" => (1920., 1080.),
            "large" => (2560., 1440.),
            _ => (1440., 900.),
        };
        let options = WindowOptions {
            show: false,
            focus: false,
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(width), px(height)),
                cx,
            ))),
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
        cx.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
            window.set_scale_factor(2.);
            let mut variants = vec![("en-light", Locale::EnglishUs, Theme::Light)];
            if !bench {
                variants.extend([
                    ("en-dark", Locale::EnglishUs, Theme::Dark),
                    ("ar-light", Locale::Arabic, Theme::Light),
                    ("ar-dark", Locale::Arabic, Theme::Dark),
                ]);
            }
            for (name, locale, theme) in variants {
                direction::set_locale(locale, cx);
                root.update(cx, |shell, cx| {
                    shell.appearance_preference = theme;
                    shell.locale = locale;
                    shell.collapsed = case == "collapsed";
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
                        shell.open_palette(window, cx);
                    }
                    shell.sync_appearance(window, cx);
                    shell.containers.update(cx, |view, cx| {
                        view.review_state(state.clone(), &case, window, cx)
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
                        "collapse", "expand", "theme", "language", "search", "filter", "single",
                        "all",
                    ] {
                        let now = Instant::now();
                        root.update(cx, |shell, cx| {
                            match phase {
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
                    break;
                }
                window.refresh();
                window.draw(cx).clear(cx);
                let pixels = window.render_snapshot().map_err(|e| e.to_string())?;
                println!("{case},{name},{},{}", pixels.width(), pixels.height());
                pixels
                    .save(folder.join(format!("{case}-{name}.png")))
                    .map_err(|e| e.to_string())?;
                if case == "confirm" {
                    use marsa_ui::gpui_component::WindowExt as _;
                    assert!(window.has_active_dialog(cx));
                    window.dispatch_keystroke(
                        gpui::Keystroke::parse("escape").map_err(|e| e.to_string())?,
                        cx,
                    );
                    window.draw(cx).clear(cx);
                    assert!(!window.has_active_dialog(cx));
                }
            }
            window.remove_window();
            Ok(())
        })
        .map_err(|e| e.to_string())??;
    }
    Ok(())
}
