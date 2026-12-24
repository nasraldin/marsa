//! Force native redraws without involving the daemon or a test-only rendering path.
use super::*;

pub(super) async fn probe(
    app: &mut gpui::AsyncApp,
    generate: impl Fn(usize) -> DockerInventory,
    large: bool,
) -> Result<(), String> {
    let now = Instant::now();
    let reports = large && std::env::var_os("MARSA_REVIEW_REPORTS").is_some();
    let resources = large && std::env::var_os("MARSA_REVIEW_RESOURCES").is_some();
    let data = if resources {
        resource_inventory(&generate)
    } else {
        generate(if reports {
            1_000
        } else if large {
            50_000
        } else {
            10
        })
    };
    let state = snapshot(data, EngineState::Ready);
    let (handle, root) = app.update(|cx| {
        let mut desktop = None;
        let handle = cx
            .open_snapshot_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1440.), px(900.)),
                        cx,
                    ))),
                    ..Default::default()
                },
                |window, cx| {
                    window.set_scale_factor(2.);
                    let root = workspace(window, cx, state);
                    root.update(cx, |shell, cx| shell.restore_review(window, cx));
                    desktop = Some(root.clone());
                    cx.new(|cx| Root::new(root, window, cx))
                },
            )
            .map_err(|e| e.to_string())?;
        Ok::<_, String>((handle, desktop.ok_or("missing desktop")?))
    })?;
    println!(
        "opened,{},{}",
        now.elapsed().as_micros(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_micros()
    );
    app.update_window(handle.into(), |_, window, cx| -> Result<(), String> {
        let t = Instant::now();
        press("cmd-k", window, cx)?;
        assert!(root.read(cx).palette_open);
        println!("keyboard,{}", t.elapsed().as_micros());
        press("escape", window, cx)?;
        assert!(!root.read(cx).palette_open);
        let t = Instant::now();
        pointer("open-inspector", root.read(cx).locale, window, cx);
        assert!(root.read(cx).editor.is_some());
        println!("pointer,{}", t.elapsed().as_micros());
        press("escape", window, cx)?;
        assert!(root.read(cx).editor.is_none());
        if resources {
            resource_draws(&root, window, cx)?;
        } else if reports {
            root.update(cx, |shell, cx| {
                shell.navigate(Route::Reports, cx);
                assert!(shell.route == Route::Reports);
                assert_eq!(shell.state.containers().len(), 1_000);
            });
            // Separate initial projection from ten forced unchanged renders.
            for step in 0..=10 {
                use crate::screens::containers::qualification::take_row_count;
                take_row_count();
                let start = Instant::now();
                window.refresh();
                window.draw(cx).clear(cx);
                let elapsed = start.elapsed().as_micros();
                let rows = take_row_count();
                println!("reports,{step},{elapsed},{rows}");
                assert!((1..40).contains(&rows), "report rendered {rows} rows");
            }
        } else if large {
            root.update(cx, |shell, cx| {
                shell.route = Route::Overview;
                cx.notify();
            });
            for enabled in [true, false] {
                root.update(cx, |shell, cx| {
                    shell.options.overview.monitoring = enabled;
                    cx.notify();
                });
                window.refresh();
                window.draw(cx).clear(cx);
                println!("begin,{enabled}");
                for i in 0..100 {
                    let start = Instant::now();
                    window.refresh();
                    window.draw(cx).clear(cx);
                    println!("redraw,{enabled},{i},{}", start.elapsed().as_micros());
                }
                for i in 0..12 {
                    window.dispatch_event(
                        gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                            position: gpui::point(px(300. + i as f32 * 70.), px(220.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.draw(cx).clear(cx);
                }
                pointer("open-bell", Locale::EnglishUs, window, cx);
                assert!(root.read(cx).notifications.open);
                press("escape", window, cx)?;
                assert!(!root.read(cx).notifications.open);
                window.resize(size(px(1280.), px(800.)));
                root.update(cx, |shell, cx| {
                    shell.appearance_preference = if enabled { Theme::Dark } else { Theme::Light };
                    cx.notify();
                });
                window.draw(cx).clear(cx);
                window.resize(size(px(1440.), px(900.)));
                println!("end,{enabled}");
            }
            let mut data = generate(50_000);
            data.containers[0].state = "running".into();
            let next = snapshot(data, EngineState::Ready);
            let start = Instant::now();
            root.update(cx, |shell, cx| {
                shell.state = next;
                shell.overview.sync_inventory(&shell.state);
                cx.notify();
            });
            window.refresh();
            window.draw(cx).clear(cx);
            println!("changed,{}", start.elapsed().as_micros());
            root.read(cx).overview.check_running(33_334);
        }
        if !large {
            window.remove_window();
        }
        Ok(())
    })
    .map_err(|e| e.to_string())??;
    if large {
        if !reports && !resources {
            for width in [1024., 1440.] {
                app.update_window(handle.into(), |_, window, _| {
                    window.resize(size(px(width), px(800.)))
                })
                .map_err(|e| e.to_string())?;
                let start = Instant::now();
                while !app
                    .update_window(handle.into(), |_, window, cx| {
                        window.draw(cx).clear(cx);
                        window.viewport_size().width == px(width)
                    })
                    .map_err(|e| e.to_string())?
                {
                    if start.elapsed() > std::time::Duration::from_secs(3) {
                        return Err("viewport did not resize".into());
                    }
                    app.background_executor()
                        .timer(std::time::Duration::from_millis(5))
                        .await;
                }
                println!("resized,{width}");
            }
        }
        app.update_window(handle.into(), |_, window, _| window.remove_window())
            .map_err(|e| e.to_string())?;
    }
    let weak = root.downgrade();
    drop(root);
    app.background_executor()
        .timer(std::time::Duration::from_millis(10))
        .await;
    assert!(weak.upgrade().is_none());
    println!("released");
    Ok(())
}

fn resource_inventory(generate: impl Fn(usize) -> DockerInventory) -> DockerInventory {
    use marsa_client::docker::{NetworkSummary, VolumeSummary};
    let count = match std::env::var("MARSA_REVIEW_RESOURCES").as_deref() {
        Ok("50000") => 50_000,
        _ => 1_000,
    };
    let mut data = generate(count);
    for i in 0..count {
        data.volumes.push(VolumeSummary {
            name: format!("volume-{i}"),
            driver: "local".into(),
            scope: "local".into(),
            created_at: None,
        });
        data.networks.push(NetworkSummary {
            id: format!("{i:064x}"),
            name: format!("network-{i}"),
            driver: "bridge".into(),
            scope: "local".into(),
            internal: false,
        });
    }
    data
}

fn resource_draws(root: &Entity<Desktop>, window: &mut Window, cx: &mut App) -> Result<(), String> {
    use crate::screens::containers::qualification::take_row_count;
    let folder = std::env::var_os("MARSA_RESOURCE_CAPTURES").map(PathBuf::from);
    let state = &root.read(cx).state;
    let count = state.containers().len();
    assert_eq!(state.volumes().len(), count);
    assert_eq!(state.networks().len(), count);
    assert_eq!(state.compose_projects().len(), count);
    let mut largest = 0;
    for route in [
        Route::Images,
        Route::Volumes,
        Route::Networks,
        Route::Compose,
    ] {
        root.update(cx, |d, cx| d.navigate(route, cx));
        for step in 0..=10 {
            take_row_count();
            let start = Instant::now();
            window.refresh();
            window.draw(cx).clear(cx);
            let elapsed = start.elapsed().as_micros();
            let rows = take_row_count();
            println!("resource,{route:?},{count},{step},{elapsed},{rows}");
            assert!(rows > 0);
            largest = largest.max(rows);
        }
        let scroll = root
            .read(cx)
            .resources
            .read(cx)
            .review_scroll_handle(route == Route::Images);
        for step in 1..=30 {
            take_row_count();
            let start = Instant::now();
            scroll.scroll_to_item_strict(step * (count - 1) / 30, gpui::ScrollStrategy::Top);
            window.refresh();
            let draw = Instant::now();
            window.draw(cx).clear(cx);
            let elapsed = draw.elapsed().as_micros();
            let input = start.elapsed().as_micros();
            let rows = take_row_count();
            println!("resource-scroll,{route:?},{count},{step},{elapsed},{rows},{input}");
            assert!(rows > 0);
            largest = largest.max(rows);
        }
        assert!(scroll.0.borrow().base_handle.offset().y < px(-20. * count as f32));
        if let Some(folder) = &folder {
            window
                .render_snapshot()
                .map_err(|e| e.to_string())?
                .save(folder.join(format!("{route:?}.png")))
                .map_err(|e| e.to_string())?;
        }
        if route != Route::Images {
            pointer("resource-row", root.read(cx).locale, window, cx);
            assert!(
                root.read(cx).resources.read(cx).review_has_detail(),
                "{route:?} row did not open"
            );
        }
    }
    assert!(largest < 50, "rendered {largest} rows in one draw");
    Ok(())
}
