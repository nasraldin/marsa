//! Service-free soak. Keep one GPUI process alive across replacements and
//! reopens. Only complete, uninterrupted workload batches earn active time.
use super::*;
use crate::screens::containers::qualification::exercise_logs;

fn parameter(name: &str) -> Result<u64, String> {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("missing or invalid {name}"))
}

pub(super) async fn run(
    app: &mut AsyncApp,
    generate: impl Fn(usize) -> DockerInventory,
) -> Result<(), String> {
    // Environment switching persists a choice. Require a fresh profile.
    let home = std::env::var("HOME").map_err(|e| e.to_string())?;
    if std::path::Path::new(&home).join(".marsa").exists()
        || std::env::var("DOCKER_HOST").ok() != Some(format!("unix://{home}/docker.sock"))
    {
        return Err("use tests/bench/hardening-soak.py for a private home".into());
    }
    let start = parameter("MARSA_SOAK_START")?;
    let minimum = parameter("MARSA_SOAK_MINIMUM")?;
    let mut remaining = parameter("MARSA_SOAK_US")?;
    let paced = remaining > 0;
    if start > 1_000_000 || minimum > 1_000_000 || remaining > 300_000_000_000 {
        return Err("invalid soak limits".into());
    }
    let mut current = None;
    let timer = app.background_executor().clone();
    let mut batch = start;
    if minimum > 4 {
        reference(app, &generate, "initial").await?;
    }
    // Keep the same window alive for long stretches after the reopen series.
    loop {
        batch += 1;
        let began = Instant::now();
        let wall = SystemTime::now();
        if current.is_none() {
            let design = LAYOUTS[batch as usize % LAYOUTS.len()];
            current = Some(Fixture::open(
                app,
                generate(10),
                design,
                batch.is_multiple_of(3),
            )?);
        }
        let fixture = current.as_ref().ok_or("missing soak window")?;
        let mut inventory = generate(10);
        let worker = inventory.containers.get_mut(3).ok_or("missing worker")?;
        worker.state = if batch.is_multiple_of(2) {
            "exited"
        } else {
            "paused"
        }
        .into();
        worker.status.clone_from(&worker.state);
        let state = snapshot(inventory, EngineState::Ready);
        fixture.replace(app, &state)?;
        for action in 1..=5 {
            let step = (batch as usize - 1) * 5 + action;
            fixture.transition(app, step)?;
            if action % 2 == 1 {
                fixture.overlays(app)?;
            }
            timer
                .timer(Duration::from_millis(if paced { 1200 } else { 1 }))
                .await;
        }
        fixture.resize(app, 1024.).await?;
        fixture.offline(app)?;
        fixture.resize(app, 1440.).await?;
        fixture.checkpoint(app, "endurance", batch as usize).await;
        let stream = batch <= 4 || batch.is_multiple_of(20);
        if batch <= 201 || stream {
            current
                .take()
                .ok_or("missing soak window")?
                .close(app)
                .await?;
        }
        if stream {
            let index = if batch <= 4 { batch - 1 } else { batch / 20 };
            let rate = [100, 1_000, 5_000, 10_000][index as usize % 4];
            exercise_logs(
                app,
                &state,
                rate,
                if index.is_multiple_of(2) { 1 } else { 32 },
            )
            .await?;
        }
        let elapsed = began.elapsed();
        let credit = if elapsed < Duration::from_secs(20)
            && wall
                .elapsed()
                .is_ok_and(|d| d.abs_diff(elapsed) < Duration::from_millis(50))
        {
            elapsed.as_micros() as u64
        } else {
            0
        };
        remaining = remaining.saturating_sub(credit);
        println!("batch,{batch},{credit},{}", elapsed.as_micros());
        if remaining == 0 && batch >= minimum {
            if let Some(last) = current {
                last.close(app).await?;
            }
            if minimum > 4 {
                reference(app, &generate, "final").await?;
            }
            println!("finished,{batch}");
            return Ok(());
        }
    }
}

// Compare the same ready window before and after the workload. Exclude
// setup and its idle period from timed stages.
async fn reference(
    app: &mut AsyncApp,
    generate: &impl Fn(usize) -> DockerInventory,
    label: &str,
) -> Result<(), String> {
    let fixture = Fixture::open(app, generate(10), LAYOUTS[0], false)?;
    fixture.checkpoint(app, label, 0).await;
    app.background_executor()
        .timer(Duration::from_secs(5))
        .await;
    fixture.checkpoint(app, label, 1).await;
    fixture.close(app).await
}

impl Fixture {
    fn replace(&self, app: &mut AsyncApp, state: &AppState) -> Result<(), String> {
        self.update(app, |window, cx| {
            self.root.update(cx, |shell, cx| {
                assert!(shell.services.is_none() && shell._store.is_none());
                shell.state = state.clone();
                shell.containers.update(cx, |view, cx| {
                    view.review_state(state.clone(), "clear", window, cx);
                });
                shell.select_style(true, window, cx);
            });
            window.draw(cx).clear(cx);
            assert!(self.root.read(cx).selecting_style());
            press("escape", window, cx)?;
            assert!(self.root.read(cx).editor.is_none());
            Ok(())
        })
    }

    fn transition(&self, app: &mut AsyncApp, step: usize) -> Result<(), String> {
        self.update(app, |window, cx| {
            let shell = self.root.read(cx);
            let ids = identities(shell);
            let mut o = shell.options;
            let index = LAYOUTS
                .iter()
                .position(|l| *l == o.design)
                .ok_or("unknown style")?;
            o.select(LAYOUTS[(index + 1) % LAYOUTS.len()]);
            o.containers.cards = !o.containers.cards;
            o.theme = if o.theme == Theme::Light {
                Theme::Dark
            } else {
                Theme::Light
            };
            o.language = if step % 6 < 3 {
                Language::English
            } else {
                Language::Arabic
            };
            let now = Instant::now();
            self.root
                .update(cx, |shell, cx| shell.apply_options(o, window, cx));
            frame(window, cx, "switch", step, now)?;
            let shell = self.root.read(cx);
            assert_eq!(ids, identities(shell));
            assert_eq!(shell.options, o);
            shell.containers.read(cx).assert_cards(o.containers.cards);
            let view = shell.containers.clone();
            view.update(cx, |v, cx| v.review_predicate(step % 2 == 1, window, cx));
            Ok(())
        })?;
        self.update(app, |window, cx| {
            window.draw(cx).clear(cx);
            let view = self.root.read(cx).containers.read(cx);
            view.assert_predicate(step % 2 == 1);
            Ok(())
        })
    }

    fn overlays(&self, app: &mut AsyncApp) -> Result<(), String> {
        self.update(app, |window, cx| {
            self.root.read(cx).focus.clone().focus(window, cx);
            window.draw(cx).clear(cx);
            press("cmd-,", window, cx)?;
            assert_eq!(self.root.read(cx).route, Route::Settings);
            press("cmd-1", window, cx)?;
            assert_eq!(self.root.read(cx).route, Route::Containers);
            pointer("navigation-engine", self.root.read(cx).locale, window, cx);
            Ok(())
        })?;
        let menu = |w: &Window| w.context_stack().iter().any(|k| k.contains("PopupMenu"));
        self.update(app, |window, cx| {
            window.draw(cx).clear(cx);
            assert!(menu(window), "environment menu failed to open");
            press("escape", window, cx)
        })?;
        // GPUI defers popup dismissal until key dispatch unwinds.
        self.update(app, |window, cx| {
            window.draw(cx).clear(cx);
            assert!(!menu(window), "environment menu failed to close");
            Ok(())
        })
    }

    async fn resize(&self, app: &mut AsyncApp, width: f32) -> Result<(), String> {
        self.update(app, |window, _| {
            window.resize(size(px(width), px(800.)));
            Ok(())
        })?;
        let start = Instant::now();
        while !self.update(app, |window, _| {
            Ok(window.viewport_size().width == px(width))
        })? {
            if start.elapsed() > Duration::from_secs(3) {
                return Err(format!("window did not resize to {width}"));
            }
            app.background_executor()
                .timer(Duration::from_millis(5))
                .await;
        }
        Ok(())
    }

    fn offline(&self, app: &mut AsyncApp) -> Result<(), String> {
        for offline in [true, false] {
            self.update(app, |window, cx| {
                let target = if offline {
                    Environment::External {
                        name: "Fixture".into(),
                        address: "unix:///fixture".into(),
                    }
                } else {
                    Environment::Marsa
                };
                self.root.update(cx, |shell, cx| {
                    shell.select_environment(target, cx);
                    let mut o = shell.options;
                    o.overview.monitoring = !offline;
                    shell.apply_options(o, window, cx);
                    shell.navigate(Route::Overview, cx);
                });
                Ok(())
            })?;
            self.update(app, |window, cx| {
                window.draw(cx).clear(cx);
                let shell = self.root.read(cx);
                assert_eq!(
                    shell.context_engine(cx),
                    Some(if offline {
                        EngineState::Failed
                    } else {
                        EngineState::Ready
                    })
                );
                assert_eq!(shell.options.overview.monitoring, !offline);
                Ok(())
            })?;
        }
        self.root
            .update(app, |shell, cx| shell.navigate(Route::Containers, cx));
        Ok(())
    }
}
