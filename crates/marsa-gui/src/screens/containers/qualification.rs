//! Native, service-free workspace fixture. Measurements exclude fixture construction
//! and report synchronous Metal texture readback separately from GPUI draw time.

use super::*;
use crate::{
    screens::resources::{self, ResourceKind, ResourcesView},
    services::qualification::stream,
    store::Store,
};
use marsa_client::{
    api::{DaemonEvent, DaemonSnapshot, EngineState, EngineStatus, daemon_event::Body},
    docker::DockerInventory,
    runtime::Background,
};
use marsa_ui::{
    direction,
    gpui::{
        AnyWindowHandle, App, AsyncApp, Bounds, ParentElement, ScrollStrategy, Styled,
        WindowBounds, WindowOptions, div, px, size,
    },
    gpui_component::Root,
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

thread_local! { static ROWS: Cell<usize> = const { Cell::new(0) }; }

pub(crate) fn count_rows(count: usize) {
    ROWS.set(ROWS.get() + count);
}

struct Images {
    state: AppState,
    view: Entity<ResourcesView>,
    environment: Entity<Environment>,
    locale: Locale,
    palette: Palette,
}

impl Render for Images {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = ScreenContext {
            state: &self.state,
            locale: self.locale,
            palette: self.palette,
            services: None,
            display: Default::default(),
        };
        div().flex().flex_col().size_full().child(resources::render(
            &screen,
            ResourceKind::Images,
            &self.view,
            &[],
            &self.environment,
            None,
            cx,
        ))
    }
}

struct Fixture {
    handle: AnyWindowHandle,
    containers: Entity<ContainerView>,
    resources: Entity<ResourcesView>,
}

impl Fixture {
    fn open(
        cx: &mut App,
        state: AppState,
        locale: Locale,
        palette: Palette,
        images: bool,
    ) -> Result<Self, String> {
        direction::set_locale(locale, cx);
        palette.apply_to_components(locale, Default::default(), cx);
        let environment = cx.new(|_| Environment::Marsa);
        let containers =
            cx.new(|cx| ContainerView::new(None, locale, palette, environment.clone(), cx));
        containers.update(cx, |view, cx| view.replace_snapshot(state.clone(), cx));
        let options = WindowOptions {
            show: false,
            focus: false,
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1120.), px(720.)),
                cx,
            ))),
            ..Default::default()
        };
        let mut resource = None;
        let handle = cx
            .open_snapshot_window(options, |window, cx| {
                let view = cx.new(|cx| ResourcesView::new(window, cx));
                resource = Some(view.clone());
                if images {
                    let screen = cx.new(|_| Images {
                        state,
                        view,
                        environment,
                        locale,
                        palette,
                    });
                    cx.new(|cx| Root::new(screen, window, cx))
                } else {
                    cx.new(|cx| Root::new(containers.clone(), window, cx))
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            handle: handle.into(),
            containers,
            resources: resource.ok_or("missing resource view")?,
        })
    }

    fn close(self, cx: &mut App) -> Result<(), String> {
        cx.update_window(self.handle, |_, window, _| window.remove_window())
            .map_err(|e| e.to_string())?;
        assert!(cx.windows().is_empty());
        Ok(())
    }

    fn frame(&self, cx: &mut App, case: &str, step: usize, input: Instant) -> Result<(), String> {
        cx.update_window(self.handle, |_, window, cx| {
            window.set_scale_factor(2.);
            window.refresh();
            ROWS.set(0);
            let start = Instant::now();
            window.draw(cx).clear(cx);
            let draw = start.elapsed().as_micros();
            let latency = input.elapsed().as_micros();
            let read = Instant::now();
            let pixels = window.render_snapshot().map_err(|e| e.to_string())?;
            let readback = read.elapsed().as_micros();
            if step == 0
                && let Some(dir) = std::env::var_os("MARSA_CAPTURE_DIR")
            {
                pixels
                    .save(std::path::Path::new(&dir).join(format!("{case}.png")))
                    .map_err(|e| e.to_string())?;
            }
            println!(
                "frame,{case},{step},{draw},{latency},{readback},{}",
                ROWS.get()
            );
            Ok(())
        })
        .map_err(|e| e.to_string())?
    }
}

fn ready(data: DockerInventory) -> AppState {
    let store = Store::default();
    store.apply(
        DaemonEvent {
            body: Some(Body::Snapshot(DaemonSnapshot {
                engine: Some(EngineStatus {
                    state: EngineState::Ready.into(),
                    ..Default::default()
                }),
                ..Default::default()
            })),
            ..Default::default()
        },
        false,
    );
    store.replace_docker(data, store.docker_revision());
    store.select(Clone::clone).current().clone()
}

async fn run(cx: &mut AsyncApp, generate: impl Fn(usize) -> DockerInventory) -> Result<(), String> {
    let timer = cx.background_executor().clone();
    if std::env::var_os("MARSA_BENCH_VISIBLE").is_some() {
        return visible(cx, ready(generate(50_000))).await;
    }
    let variants = [
        ("en-light", Locale::EnglishUs, Palette::Light),
        ("en-dark", Locale::EnglishUs, Palette::Dark),
        ("ar-light", Locale::Arabic, Palette::Light),
        ("ar-dark", Locale::Arabic, Palette::Dark),
    ];
    for count in [100, 1_000, 5_000, 10_000, 50_000] {
        let data = generate(count);
        let start = Instant::now();
        let state = ready(data);
        println!("index,{count},{}", start.elapsed().as_micros());
        for i in 0..5 {
            let start = Instant::now();
            let containers = state.containers().values().cloned().collect::<Vec<_>>();
            let images = state.images().values().cloned().collect::<Vec<_>>();
            let (outdated, _) = marsa_client::docker::local_image_updates(&containers, &images);
            assert_eq!(outdated, 0);
            println!("updates,{count},{i},{}", start.elapsed().as_micros());
        }
        for (name, locale, palette) in variants {
            if count != 1_000 && name != "en-light" {
                continue;
            }
            for page in ["containers", "images", "list", "selected"] {
                if page == "selected" && name != "en-light" {
                    continue;
                }
                let case = format!("{page}-{name}-{count}");
                let start = Instant::now();
                let fixture = cx.update(|cx| {
                    Fixture::open(cx, state.clone(), locale, palette, page != "containers")
                })?;
                println!("open,{case},{}", start.elapsed().as_micros());
                for step in 0..=30 {
                    if page == "selected" && step == 1 {
                        fixture
                            .resources
                            .update(cx, |view, cx| view.select_fixture(count, cx));
                    }
                    let index = step * (count - 20) / 30;
                    cx.update(|cx| {
                        let input = Instant::now();
                        if page == "containers" {
                            fixture.containers.update(cx, |view, cx| {
                                view.list_scroll
                                    .scroll_to_item_strict(index, ScrollStrategy::Top);
                                cx.notify();
                            });
                        } else {
                            fixture.resources.update(cx, |view, cx| {
                                view.exercise_images(index, page == "list", cx)
                            });
                        }
                        fixture.frame(cx, &case, step, input)
                    })?;
                    timer.timer(Duration::from_millis(1)).await;
                }
                cx.update(|cx| fixture.close(cx))?;
            }
        }
    }
    let state = ready(generate(100));
    for rate in [1_000, 10_000, 50_000, 100_000] {
        for sources in [1, 32] {
            let case = format!("logs-{rate}-{sources}");
            let runtime = Background::new().map_err(|e| e.to_string())?;
            let fixture = cx.update(|cx| {
                Fixture::open(cx, state.clone(), Locale::Arabic, Palette::Dark, false)
            })?;
            let start = Instant::now();
            fixture.containers.update(cx, |view, cx| {
                view.focused = view
                    .state
                    .containers()
                    .keys()
                    .next()
                    .cloned()
                    .map(ContainerTarget::Marsa);
                view.set_tab(Tab::Logs, cx);
                view.logs.set_stream_count(sources);
                for i in 0..sources {
                    view.stream_tasks.push(logs::follow(
                        stream(&runtime, start, rate, i, sources),
                        format!("svc-{i}").into(),
                        cx,
                    ));
                }
            });
            for step in 0.. {
                if start.elapsed() > Duration::from_secs(30) {
                    return Err(format!("{case} timed out"));
                }
                let finished = cx.update(|cx| {
                    let input = Instant::now();
                    fixture
                        .containers
                        .update(cx, |view, cx| view.logs.exercise(step, cx));
                    fixture.frame(cx, &case, step, input)?;
                    Ok::<_, String>(step >= 14 && fixture.containers.read(cx).logs.finished(rate))
                })?;
                if finished {
                    break;
                }
                timer.timer(Duration::from_millis(12)).await;
            }
            println!("delivery,{case},{}", start.elapsed().as_micros());
            cx.update(|cx| fixture.close(cx))?;
        }
    }
    for i in 0..100 {
        let start = Instant::now();
        let weak = cx.update(|cx| {
            let window =
                Fixture::open(cx, state.clone(), Locale::EnglishUs, Palette::Light, false)?;
            let weak = window.containers.downgrade();
            window.frame(cx, "reopen", i, start)?;
            window.close(cx)?;
            Ok::<_, String>(weak)
        })?;
        timer.timer(Duration::from_millis(5)).await;
        assert!(weak.upgrade().is_none(), "retained container view {i}");
        println!("close,{i},{}", start.elapsed().as_micros());
    }
    Ok(())
}

// Opt in separately. Occlusion, the Dock and the user's current display
// affect these intervals. A frame callback is not a presentation timestamp.
async fn visible(cx: &mut AsyncApp, state: AppState) -> Result<(), String> {
    let timer = cx.background_executor().clone();
    let (handle, view) = cx.update(|cx| {
        let locale = Locale::EnglishUs;
        let palette = Palette::Light;
        palette.apply_to_components(locale, Default::default(), cx);
        let environment = cx.new(|_| Environment::Marsa);
        let view = cx.new(|cx| ContainerView::new(None, locale, palette, environment, cx));
        view.update(cx, |view, cx| view.replace_snapshot(state, cx));
        let root = view.clone();
        let handle = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1120.), px(720.)),
                    cx,
                ))),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| Root::new(root, window, cx)),
        );
        (handle, view)
    });
    let handle = AnyWindowHandle::from(handle.await.map_err(|e| e.to_string())?);
    timer.timer(Duration::from_millis(600)).await;
    for (phase, width) in [
        ("resize", 940.),
        ("expand", 1120.),
        ("minimize", 0.),
        ("restore", 0.),
    ] {
        let start = Instant::now();
        cx.update_window(handle, |_, window, _| match phase {
            "minimize" => window.minimize_window(),
            "restore" => window.activate_window(),
            _ => window.resize(size(px(width), px(720.))),
        })
        .map_err(|e| e.to_string())?;
        loop {
            let done = cx
                .update_window(handle, |_, window, _| {
                    window.is_visible() == (phase != "minimize")
                        && (width == 0. || window.viewport_size().width == px(width))
                })
                .map_err(|e| e.to_string())?;
            if done {
                break;
            }
            if start.elapsed() > Duration::from_secs(4) {
                return Err(format!("window did not {phase}"));
            }
            timer.timer(Duration::from_millis(2)).await;
        }
        println!("transition,{phase},{}", start.elapsed().as_micros());
        timer.timer(Duration::from_millis(500)).await;
    }
    let done = std::rc::Rc::new(Cell::new(false));
    let start = Instant::now();
    cx.update_window(handle, |_, window, _| {
        scroll_frame(window, view, 0, start, done.clone());
    })
    .map_err(|e| e.to_string())?;
    while !done.get() {
        if start.elapsed() > Duration::from_secs(30) {
            return Err("onscreen scroll timed out".to_owned());
        }
        timer.timer(Duration::from_millis(10)).await;
    }
    cx.update_window(handle, |_, window, _| window.remove_window())
        .map_err(|e| e.to_string())
}

fn scroll_frame(
    window: &mut Window,
    view: Entity<ContainerView>,
    step: usize,
    last: Instant,
    done: std::rc::Rc<Cell<bool>>,
) {
    window.on_next_frame(move |window, cx| {
        let now = Instant::now();
        println!(
            "callback,{step},{},{}",
            now.duration_since(last).as_micros(),
            window.is_visible()
        );
        if step == 120 {
            done.set(true);
            return;
        }
        view.update(cx, |view, cx| {
            view.list_scroll
                .scroll_to_item_strict(step * 400, ScrollStrategy::Top);
            cx.notify();
        });
        scroll_frame(window, view, step + 1, now, done);
    });
}

/// Measure production views, injected log streams and window lifetimes without contacting Docker.
pub fn qualify(generate: impl Fn(usize) -> DockerInventory + 'static) {
    marsa_ui::run_qualification(move |cx| {
        cx.spawn(async move |cx| {
            if let Err(error) = run(cx, generate).await {
                eprintln!("{error}");
                std::process::exit(1);
            }
            std::process::exit(0);
        })
        .detach();
    });
}
