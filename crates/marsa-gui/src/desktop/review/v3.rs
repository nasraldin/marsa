//! Exercise live composition changes in one native window. Keep matrix,
//! lifecycle and historical benchmark series separate. The sampler runs
//! outside the app, and readback never counts towards synchronous draw time.
mod endurance;

use super::*;
use marsa_ui::{
    gpui::{AnyWindowHandle, AsyncApp},
    preferences::{BackgroundStyle, WorkspacePreferences},
    tokens::workspace::Density,
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, SystemTime},
};

const LAYOUTS: [WorkspaceDesign; 4] = [
    WorkspaceDesign::Lagoon,
    WorkspaceDesign::Studio,
    WorkspaceDesign::Tide,
    WorkspaceDesign::Harbor,
];

struct Fixture {
    handle: AnyWindowHandle,
    root: Entity<Desktop>,
}

pub(super) async fn run(
    app: &mut AsyncApp,
    generate: impl Fn(usize) -> DockerInventory,
    mode: &str,
) -> Result<(), String> {
    let phase = std::env::var("MARSA_REVIEW_PHASE").unwrap_or_default();
    if mode == "stress" && phase == "endurance" {
        return endurance::run(app, generate).await;
    }
    if mode == "stress" {
        let steps = match phase.as_str() {
            "layout" | "view" => 100,
            "combined" => 200,
            _ => return Err("unknown stress phase".into()),
        };
        let creations = app.update(|cx| {
            [
                track::<Desktop>(cx),
                track::<ContainerView>(cx),
                track::<ResourcesView>(cx),
                track::<SystemView>(cx),
                track::<Environment>(cx),
            ]
        });
        let fixture = Fixture::open(app, generate(10), LAYOUTS[0], false)?;
        fixture.stress(app, &phase, steps).await?;
        for (_, created) in &creations {
            assert_eq!(created.get(), 1, "unexpected workspace entity count");
        }
        return fixture.close(app).await;
    }

    let design = design(&std::env::var("MARSA_REVIEW_DESIGN").unwrap_or_default());
    println!("config,{design:?},{phase}");
    if matches!(phase.as_str(), "settled-table" | "settled-cards") {
        // Measure the same 50k first window without retaining the matrix's
        // readback textures or changing its inventory, layout or selection.
        let fixture = Fixture::open(app, generate(50_000), design, phase == "settled-cards")?;
        fixture.checkpoint(app, "startup", 0).await;
        app.background_executor()
            .timer(Duration::from_secs(20))
            .await;
        fixture.checkpoint(app, "settled", 0).await;
        return fixture.close(app).await;
    }
    // Start each process at 50k to isolate startup and peak samples from
    // previous windows. The later sizes are warm in-process opens.
    let counts: &[usize] = if std::env::var_os("MARSA_REVIEW_EXPLORATORY").is_some() {
        &[100_000]
    } else {
        &[50_000, 0, 1, 10, 100, 1_000, 5_000, 10_000]
    };
    for &count in counts {
        println!("count,{count}");
        let fixture = Fixture::open(app, generate(count), design, phase == "cards")?;
        fixture.matrix(app, count).await?;
        fixture.close(app).await?;
    }
    Ok(())
}

// Identity checks alone would miss a second, short-lived workspace.
fn track<T: 'static>(cx: &App) -> (Subscription, Rc<Cell<usize>>) {
    let count = Rc::new(Cell::new(0));
    let created = count.clone();
    let subscription = cx.observe_new::<T>(move |_, _, _| created.set(created.get() + 1));
    (subscription, count)
}

impl Fixture {
    fn open(
        app: &AsyncApp,
        inventory: DockerInventory,
        design: WorkspaceDesign,
        cards: bool,
    ) -> Result<Self, String> {
        let index = Instant::now();
        let state = snapshot(inventory, EngineState::Ready);
        println!("index,{}", index.elapsed().as_micros());
        let mut options = WorkspacePreferences::default();
        options.select(design);
        options.theme = Theme::Light;
        options.language = Language::English;
        options.containers.cards = cards;
        let start = Instant::now();
        let fixture = app.update(|cx| {
            // The preceding window finishes in Arabic. The app-wide
            // direction outlives it even though a new Desktop starts in English.
            direction::set_locale(Locale::EnglishUs, cx);
            let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
            let mut desktop = None;
            let handle = cx
                .open_snapshot_window(
                    WindowOptions {
                        show: false,
                        focus: false,
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    |window, cx| {
                        // open_snapshot_window draws before returning. Resolve the
                        // requested layout and rows before that first projection.
                        window.set_scale_factor(2.);
                        let root = workspace(window, cx, state);
                        root.update(cx, |shell, cx| shell.apply_options(options, window, cx));
                        desktop = Some(root.clone());
                        cx.new(|cx| Root::new(root, window, cx))
                    },
                )
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(Self {
                handle: handle.into(),
                root: desktop.ok_or("desktop missing")?,
            })
        })?;
        let epoch = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_micros();
        println!("first,{},{}", start.elapsed().as_micros(), epoch);
        app.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            assert_eq!(
                cx.key_bindings()
                    .borrow()
                    .bindings_for_action(&OpenCommandPalette)
                    .count(),
                1
            );
            let shell = fixture.root.read(cx);
            assert_eq!(shell.options.design, design);
            shell.containers.read(cx).assert_cards(cards);
        });
        Ok(fixture)
    }

    fn update<T>(
        &self,
        app: &mut AsyncApp,
        action: impl FnOnce(&mut Window, &mut App) -> Result<T, String>,
    ) -> Result<T, String> {
        app.update_window(self.handle, |_, window, cx| action(window, cx))
            .map_err(|e| e.to_string())?
    }

    async fn close(self, app: &mut AsyncApp) -> Result<(), String> {
        let weak = self.root.downgrade();
        let view = app.update(|cx| self.root.read(cx).containers.downgrade());
        drop(self.root);
        app.update_window(self.handle, |_, window, _| window.remove_window())
            .map_err(|e| e.to_string())?;
        app.background_executor()
            .timer(Duration::from_millis(10))
            .await;
        app.update(|cx| assert!(cx.windows().is_empty()));
        assert!(
            weak.upgrade().is_none() && view.upgrade().is_none(),
            "retained workspace"
        );
        println!("released");
        Ok(())
    }

    async fn matrix(&self, app: &mut AsyncApp, count: usize) -> Result<(), String> {
        self.update(app, |window, cx| {
            let now = Instant::now();
            press("cmd-k", window, cx)?;
            let elapsed = now.elapsed().as_micros();
            assert!(self.root.read(cx).palette_open);
            println!("action,palette,{elapsed}");
            press("escape", window, cx)?;
            assert!(!self.root.read(cx).palette_open);
            Ok(())
        })?;
        if count >= 50_000 {
            self.update(app, |window, cx| {
                let view = self.root.read(cx).containers.clone();
                let focus = view.read(cx).review_list_focus();
                focus.focus(window, cx);
                window.draw(cx).clear(cx);
                press("pagedown", window, cx)?;
                let page = view.read(cx).review_offset();
                assert!(page > 0.);
                press("end", window, cx)?;
                assert!(view.read(cx).review_offset() > page);
                press("tab", window, cx)?;
                assert!(!focus.is_focused(window) && focus.contains_focused(window, cx));
                press("home", window, cx)?;
                assert_eq!(view.read(cx).review_offset(), 0.);
                assert!(focus.is_focused(window));
                Ok(())
            })?;
            self.checkpoint(app, "startup", 0).await;
        }
        self.update(app, |window, cx| {
            let rows = self.root.read(cx).containers.read(cx).review_visual_rows();
            assert!(rows > 0 || count == 0);
            let frames = if count >= 50_000 { 30 } else { 10 };
            for step in 1..=frames {
                let index = step * rows.saturating_sub(20) / frames;
                let now = Instant::now();
                if rows != 0 {
                    self.root.read(cx).containers.read(cx).review_scroll(index);
                }
                frame(window, cx, "frame", step, now)?;
            }
            if count != 0 {
                self.actions(window, cx, count);
            }
            Ok(())
        })?;
        if count >= 50_000 {
            self.checkpoint(app, "active", 0).await;
        }
        Ok(())
    }

    fn actions(&self, window: &mut Window, cx: &mut App, count: usize) {
        if count >= 50_000 {
            for style in [
                BackgroundStyle::Gradient,
                BackgroundStyle::Solid,
                BackgroundStyle::Tint,
            ] {
                self.root.update(cx, |shell, cx| {
                    let mut options = shell.options;
                    options.style = style;
                    shell.apply_options(options, window, cx);
                });
                for i in 0..=10 {
                    window.refresh();
                    let start = Instant::now();
                    window.draw(cx).clear(cx);
                    if i > 0 {
                        println!("background,{style:?},{}", start.elapsed().as_micros());
                    }
                }
            }
        }
        // Compare unfiltered switches with later switches under a Running
        // filter and a selection covering the complete inventory.
        let original = self.root.read(cx).options.design;
        for phase in [
            "full-view",
            "restore-view",
            "full-layout",
            "restore-layout",
            "columns",
            "density",
            "sidebar",
            "theme",
            "language",
            "english",
            "arabic-repeat",
            "light",
            "dark-repeat",
            "sort",
            "group",
            "inspector",
            "close-inspector",
            "search",
            "filter",
            "single",
            "all",
            "view",
            "layout",
            "resize-request",
        ] {
            let now = Instant::now();
            self.root.update(cx, |shell, cx| {
                let mut o = shell.options;
                match phase {
                    "columns" => o.show_age = !o.show_age,
                    "density" => o.compact = !o.compact,
                    "sidebar" => o.set_collapsed(!o.collapsed),
                    "theme" | "dark-repeat" => o.theme = Theme::Dark,
                    "light" => o.theme = Theme::Light,
                    "language" | "arabic-repeat" => o.language = Language::Arabic,
                    "english" => o.language = Language::English,
                    "sort" => o.containers.descending = !o.containers.descending,
                    "group" => o.containers.flat = !o.containers.flat,
                    "full-view" | "restore-view" | "view" => {
                        o.containers.cards = !o.containers.cards
                    }
                    "restore-layout" => o.select(original),
                    "full-layout" | "layout" => o.select(if o.design == LAYOUTS[0] {
                        LAYOUTS[1]
                    } else {
                        LAYOUTS[0]
                    }),
                    "resize-request" => return window.resize(size(px(1024.), px(700.))),
                    _ => {
                        return shell
                            .containers
                            .update(cx, |v, cx| v.review_edit(phase, window, cx));
                    }
                }
                shell.apply_options(o, window, cx);
            });
            window.refresh();
            let applied = now.elapsed().as_micros();
            window.draw(cx).clear(cx);
            println!("action,{phase},{},{applied}", now.elapsed().as_micros());
            let shell = self.root.read(cx);
            let view = shell.containers.read(cx);
            view.assert_inspector(phase == "inspector");
            view.assert_cards(shell.options.containers.cards);
            if matches!(phase, "full-layout" | "restore-layout" | "layout") {
                assert_eq!(shell.options.design == original, phase == "restore-layout");
            }
        }
    }

    async fn stress(&self, app: &mut AsyncApp, phase: &str, steps: usize) -> Result<(), String> {
        let (ids, inventory, images) = self.update(app, |window, cx| {
            let shell = self.root.read(cx);
            let ids = identities(shell);
            let inventory = shell.state.containers();
            let images = shell.state.images();
            shell.containers.clone().update(cx, |view, cx| {
                view.review_range(cx);
                view.review_edit("diagnose", window, cx);
            });
            window.refresh();
            window.draw(cx).clear(cx);
            Ok((ids, inventory, images))
        })?;
        self.checkpoint(app, phase, 0).await;
        for step in 1..=steps {
            let combined = phase == "combined";
            let design = if phase == "view" {
                LAYOUTS[0]
            } else {
                LAYOUTS[step % LAYOUTS.len()]
            };
            let cards = match phase {
                "view" => step % 2 == 1,
                "combined" => step % 3 == 1,
                _ => false,
            };
            let inspector = combined && step % 10 >= 8;
            self.update(app, |window, cx| {
                let now = Instant::now();
                self.root.update(cx, |shell, cx| {
                    let mut o = shell.options;
                    if phase != "view" {
                        o.select(design);
                    }
                    o.containers.cards = cards;
                    if combined {
                        o.compact = step / 3 % 2 == 1;
                        o.theme = if step / 5 % 2 == 1 {
                            Theme::Dark
                        } else {
                            Theme::Light
                        };
                        o.language = if step / 7 % 2 == 1 {
                            Language::Arabic
                        } else {
                            Language::English
                        };
                        o.set_collapsed(step / 11 % 2 == 1);
                        if matches!(step % 10, 8 | 0) {
                            let case = if inspector {
                                "inspector"
                            } else {
                                "close-inspector"
                            };
                            shell
                                .containers
                                .update(cx, |view, cx| view.review_edit(case, window, cx));
                        }
                    }
                    shell.apply_options(o, window, cx);
                });
                frame(window, cx, "switch", step, now)?;
                let shell = self.root.read(cx);
                assert_eq!(ids, identities(shell));
                assert!(Arc::ptr_eq(&inventory, &shell.state.containers()));
                assert!(Arc::ptr_eq(&images, &shell.state.images()));
                assert_eq!(shell.route, Route::Containers);
                assert_eq!(shell.options.design, design);
                assert!(shell.environment.read(cx).includes_marsa());
                if combined {
                    assert_eq!(shell.collapsed, step / 11 % 2 == 1);
                }
                assert_eq!(
                    shell.locale == Locale::Arabic,
                    combined && step / 7 % 2 == 1
                );
                assert_eq!(
                    shell.appearance_preference == Theme::Dark,
                    combined && step / 5 % 2 == 1
                );
                assert_eq!(
                    workspace::density(cx) == Density::Compact,
                    combined && step / 3 % 2 == 1
                );
                let view = shell.containers.read(cx);
                view.assert_cards(cards);
                view.assert_diagnosis();
                view.assert_inspector(inspector);
                Ok(())
            })?;
            if matches!(step % 100, 0 | 10 | 25 | 50 | 75) {
                self.checkpoint(app, phase, step).await;
            } else {
                app.background_executor()
                    .timer(Duration::from_millis(1))
                    .await;
            }
        }
        app.background_executor()
            .timer(Duration::from_secs(3))
            .await;
        self.checkpoint(app, "settled", steps).await;
        Ok(())
    }

    async fn checkpoint(&self, app: &AsyncApp, phase: &str, step: usize) {
        app.update(|cx| {
            let shell = self.root.read(cx);
            assert_eq!(cx.windows().len(), 1);
            assert!(shell.services.is_none() && shell._store.is_none());
            assert!(shell._inventory_refresh.is_none());
            assert!(shell.setup_task.is_none());
            let pending_timer = shell.containers.read(cx).assert_idle_tasks();
            println!("checkpoint,{phase},{step},{}", usize::from(pending_timer));
        });
        // Give the external PID sampler time without blocking the event loop.
        app.background_executor()
            .timer(Duration::from_millis(125))
            .await;
    }
}

fn identities(shell: &Desktop) -> [gpui::EntityId; 5] {
    [
        shell.containers.entity_id(),
        shell.resources.entity_id(),
        shell.system.entity_id(),
        shell.query.entity_id(),
        shell.environment.entity_id(),
    ]
}

fn frame(
    window: &mut Window,
    cx: &mut App,
    label: &str,
    step: usize,
    input: Instant,
) -> Result<(), String> {
    window.refresh();
    let start = Instant::now();
    window.draw(cx).clear(cx);
    let draw = start.elapsed().as_micros();
    let latency = input.elapsed().as_micros();
    let read = Instant::now();
    window.render_snapshot().map_err(|e| e.to_string())?;
    println!(
        "{label},{step},{draw},{latency},{}",
        read.elapsed().as_micros()
    );
    Ok(())
}
