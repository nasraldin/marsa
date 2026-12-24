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
thread_local! { pub(super) static SELECTION_VISITS: Cell<usize> = const { Cell::new(0) }; }

pub(crate) fn count_rows(count: usize) {
    ROWS.set(ROWS.get() + count);
}

/// Drain the fixture's per-thread row counter around one forced draw.
#[cfg(feature = "design-preview")]
pub(crate) fn take_row_count() -> usize {
    ROWS.replace(0)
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
        let palette = palette.with_accent(Default::default());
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
            SELECTION_VISITS.set(0);
            let start = Instant::now();
            window.draw(cx).clear(cx);
            let draw = start.elapsed().as_micros();
            let latency = input.elapsed().as_micros();
            let read = Instant::now();
            let pixels = window.render_snapshot().map_err(|e| e.to_string())?;
            let readback = read.elapsed().as_micros();
            if step > 0 && case.starts_with("bulk-") {
                assert_eq!(SELECTION_VISITS.get(), 0, "rescanned selected containers");
                assert!((1..40).contains(&ROWS.get()));
            }
            if step == 12 && case.starts_with("logs-100000-") {
                assert!(
                    (1..120).contains(&ROWS.get()),
                    "wrapped rows must be viewport bounded"
                );
            }
            if (step == 0
                || (step == 12
                    && case.starts_with("logs-")
                    && std::env::var_os("MARSA_BENCH_LOG_CAPTURE").is_some()))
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
    snapshot(data, EngineState::Ready)
}

pub(crate) fn snapshot(data: DockerInventory, engine: EngineState) -> AppState {
    let store = Store::default();
    store.apply(
        DaemonEvent {
            body: Some(Body::Snapshot(DaemonSnapshot {
                engine: Some(EngineStatus {
                    state: engine.into(),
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
    if std::env::var_os("MARSA_REVIEW").is_some() {
        // A synchronous run otherwise finishes before GPUI can publish its first PNG.
        use marsa_ui::gpui::{ImgResourceLoader, Resource};
        let mut marks = vec![marsa_ui::MARSA_MARK];
        if crate::screens::workspace::PREVIEW {
            // Snapshot windows can close before the first async decode. Warm
            // the actual separate layers used in the passive sidebar mark.
            // The ordinary desktop still loads only the artwork it displays.
            marks.extend([
                "marsa/status/name/en-light.svg",
                "marsa/status/name/en-dark.svg",
                "marsa/status/name/ar-light.svg",
                "marsa/status/name/ar-dark.svg",
                "marsa/status/expanded/manta-rest.png",
                "marsa/status/expanded/manta-stopped.png",
                "marsa/status/compact/manta-rest.png",
                "marsa/status/compact/manta-stopped.png",
            ]);
            for locale in [Locale::EnglishUs, Locale::Arabic] {
                for palette in [Palette::Light, Palette::Dark] {
                    marks.push(marsa_ui::workspace_logo(locale, palette.is_dark()));
                }
            }
        }
        for mark in marks {
            let source = Resource::Embedded(mark.into());
            let start = Instant::now();
            loop {
                if let Some(result) = cx.update(|cx| cx.fetch_asset::<ImgResourceLoader>(&source)) {
                    result.map_err(|e| e.to_string())?;
                    break;
                }
                if start.elapsed() > Duration::from_secs(5) {
                    return Err("brand asset did not load".into());
                }
                cx.background_executor()
                    .timer(Duration::from_millis(5))
                    .await;
            }
        }
        return crate::desktop::review::capture(cx, generate).await;
    }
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
    if std::env::var_os("MARSA_BENCH_VARIANTS").is_some() {
        let state = ready(generate(1_000));
        for (name, locale, palette) in variants {
            for images in [false, true] {
                cx.update(|cx| {
                    let fixture = Fixture::open(cx, state.clone(), locale, palette, images)?;
                    let page = if images {
                        fixture.frame(cx, "prepare", 1, Instant::now())?;
                        fixture
                            .resources
                            .update(cx, |view, cx| view.select_fixture(1_000, cx));
                        "selection"
                    } else {
                        fixture.containers.update(cx, |view, cx| {
                            view.focused = view
                                .state
                                .containers()
                                .keys()
                                .next()
                                .cloned()
                                .map(ContainerTarget::Marsa);
                            view.set_tab(Tab::Logs, cx);
                            view.logs.fill_wrapped();
                            cx.notify();
                        });
                        "wrapped"
                    };
                    fixture.frame(cx, &format!("{page}-{name}"), 0, Instant::now())?;
                    if !images {
                        assert!((1..120).contains(&ROWS.get()));
                        fixture.containers.read(cx).logs.scroll_wrapped_history()?;
                        fixture.frame(cx, "anchor", 1, Instant::now())?;
                        let before = fixture
                            .containers
                            .read(cx)
                            .logs
                            .wrapped_anchor()
                            .ok_or("missing log anchor")?;
                        assert!((510..900).contains(&before));
                        for step in 2..=5 {
                            fixture.containers.update(cx, |view, cx| {
                                view.logs.roll_wrapped_history();
                                cx.notify();
                            });
                            fixture.frame(cx, "anchor", step, Instant::now())?;
                            assert_eq!(
                                fixture.containers.read(cx).logs.wrapped_anchor(),
                                Some(before)
                            );
                        }
                    }
                    fixture.close(cx)
                })?;
                timer.timer(Duration::from_millis(5)).await;
            }
        }
        return Ok(());
    }
    // Switching engines must invalidate registry-derived filter results, even
    // when the next endpoint reports an identical container ID and tag.
    let fixture = cx.update(|cx| {
        Fixture::open(
            cx,
            ready(generate(100)),
            Locale::EnglishUs,
            Palette::Light,
            false,
        )
    })?;
    fixture.containers.update(cx, list::check_projection);
    let environment = fixture.containers.update(cx, |view, cx| {
        let id = view
            .state
            .containers()
            .keys()
            .next()
            .cloned()
            .ok_or("missing row")?;
        view.overview_outdated_containers.insert(id);
        view.set_status_filter(StatusFilter::Updates, cx);
        Ok::<_, String>(view.environment.clone())
    })?;
    environment.update(cx, |value, cx| {
        *value = Environment::External {
            name: "Other".into(),
            address: "unix:///fixture".into(),
        };
        cx.notify();
    });
    timer.timer(Duration::from_millis(5)).await;
    cx.update(|cx| {
        assert!(
            fixture
                .containers
                .read(cx)
                .overview_outdated_containers
                .is_empty()
        )
    });
    cx.update(|cx| fixture.close(cx))?;
    let bulk = std::env::var_os("MARSA_BENCH_BULK").is_some();
    let pages: &[&str] = if bulk {
        &["bulk"]
    } else {
        &["containers", "images", "list", "selected"]
    };
    for count in [100, 1_000, 5_000, 10_000, 50_000] {
        let data = generate(count);
        let start = Instant::now();
        let state = ready(data);
        println!("index,{count},{}", start.elapsed().as_micros());
        for i in 0..5 {
            let start = Instant::now();
            let outdated = marsa_client::docker::ImageUpdates::local(
                state.containers().values(),
                state.images().values(),
            )
            .containers
            .len();
            assert_eq!(outdated, 0);
            println!("updates,{count},{i},{}", start.elapsed().as_micros());
        }
        for (name, locale, palette) in variants {
            if count != 1_000 && name != "en-light" {
                continue;
            }
            for &page in pages {
                if page == "selected" && name != "en-light" {
                    continue;
                }
                let case = format!("{page}-{name}-{count}");
                let start = Instant::now();
                let containers = matches!(page, "containers" | "bulk");
                let fixture =
                    cx.update(|cx| Fixture::open(cx, state.clone(), locale, palette, !containers))?;
                println!("open,{case},{}", start.elapsed().as_micros());
                if bulk {
                    let start = Instant::now();
                    fixture.containers.update(cx, |view, cx| {
                        view.selected = Rc::new(view.state.containers().keys().cloned().collect());
                        cx.notify();
                    });
                    println!("select,{case},{}", start.elapsed().as_micros());
                }
                for step in 0..=30 {
                    if page == "selected" && step == 1 {
                        fixture
                            .resources
                            .update(cx, |view, cx| view.select_fixture(count, cx));
                    }
                    let index = step * (count - 20) / 30;
                    cx.update(|cx| {
                        let input = Instant::now();
                        if containers {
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
    if bulk {
        return Ok(());
    }
    let state = ready(generate(100));
    for rate in [1_000, 10_000, 50_000, 100_000] {
        for sources in [1, 32] {
            exercise_logs(cx, &state, rate, sources).await?;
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

/// Exercise the bounded service and view queues without a real engine.
pub(crate) async fn exercise_logs(
    cx: &mut AsyncApp,
    state: &AppState,
    rate: usize,
    sources: usize,
) -> Result<(), String> {
    let timer = cx.background_executor().clone();
    let case = format!("logs-{rate}-{sources}");
    let runtime = Background::new().map_err(|e| e.to_string())?;
    let fixture =
        cx.update(|cx| Fixture::open(cx, state.clone(), Locale::Arabic, Palette::Dark, false))?;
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
    fixture.containers.update(cx, |view, cx| {
        assert_eq!(view.stream_tasks.len(), sources);
        view.close_detail(cx);
        assert!(view.stream_tasks.is_empty());
    });
    cx.update(|cx| fixture.close(cx))?;
    Ok(())
}

// Opt in separately. Occlusion, the Dock and the user's current display
// affect these intervals. A frame callback is not a presentation timestamp.
async fn visible(cx: &mut AsyncApp, state: AppState) -> Result<(), String> {
    let timer = cx.background_executor().clone();
    let (handle, view) = cx.update(|cx| {
        let locale = Locale::EnglishUs;
        let palette = Palette::Light.with_accent(Default::default());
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
    cx.update(|cx| cx.activate(true));
    timer.timer(Duration::from_millis(600)).await;
    cx.update_window(handle, |_, window, cx| {
        println!(
            "display,{},{}",
            window.refresh_interval(cx).unwrap_or_default().as_micros(),
            window.is_visible()
        );
    })
    .map_err(|e| e.to_string())?;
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
                let actual = cx
                    .update_window(handle, |_, window, _| {
                        (window.viewport_size(), window.visibility())
                    })
                    .map_err(|e| e.to_string())?;
                return Err(format!("window did not {phase} {actual:?}"));
            }
            timer.timer(Duration::from_millis(2)).await;
        }
        println!("transition,{phase},{}", start.elapsed().as_micros());
        timer.timer(Duration::from_millis(500)).await;
    }
    let done = std::rc::Rc::new(Cell::new(false));
    let start = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        // Initiate scrolling as a real input does. Registering a callback alone
        // can leave an idle macOS display link asleep after a restore.
        view.update(cx, |view, cx| {
            view.list_scroll
                .scroll_to_item_strict(1, ScrollStrategy::Top);
            cx.notify();
        });
        window.refresh();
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
    if std::env::var("MARSA_REVIEW").as_deref() == Ok("interactive") {
        let _ = marsa_ui::run(move |window, cx, _| {
            let state = if std::env::var_os("MARSA_REVIEW_STOPPED").is_some() {
                snapshot(generate(0), EngineState::Stopped)
            } else {
                ready(generate(10))
            };
            crate::desktop::review::workspace(window, cx, state)
        });
        return;
    }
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

impl ContainerView {
    pub(crate) fn review_state(
        &mut self,
        state: AppState,
        case: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_snapshot(state, cx);
        self.prepare_search(window, cx);
        if case == "clear" {
            self.set_status_filter(StatusFilter::All, cx);
            self.query.clear();
            if let Some(i) = &self.input {
                i.update(cx, |v, cx| v.set_value("", window, cx));
            }
            self.review_scroll(0);
        }
        let ids = self.state.containers();
        let n = match case {
            "single" => 1,
            "hidden" | "multi" | "confirm" | "pending" => 3,
            "all" => ids.len(),
            _ => 0,
        };
        self.selected = Rc::new(ids.keys().take(n).cloned().collect());
        self.command_pending = case == "pending";
        self.command_failed = case == "failure";
        if case == "create" {
            create::open(self, window, cx);
        }
        if case == "confirm" {
            self.request_remove(self.selected.iter().cloned().collect(), window, cx);
        }
        for (name, tab) in [
            ("detail", Tab::Overview),
            ("logs", Tab::Logs),
            ("stats", Tab::Stats),
            ("inspect", Tab::Inspect),
            ("terminal", Tab::Terminal),
            ("files", Tab::Files),
        ] {
            if case == name
                && let Some(id) = ids.keys().next()
            {
                self.open_detail(ContainerTarget::Marsa(id.clone()), cx);
                self.set_tab(tab, cx);
            }
        }
        if !super::super::workspace::PREVIEW {
            self.mode = match case {
                "cards" => list::ViewMode::Cards,
                "tree" => list::ViewMode::Tree,
                "list" | "calm" => list::ViewMode::List,
                _ => list::ViewMode::Table,
            };
        } else if case.split('-').any(|part| part == "cards") {
            self.mode = list::ViewMode::Cards;
        } else if matches!(case, "list" | "calm") {
            self.mode = list::ViewMode::Table;
            self.flat = true;
        } else if case == "tree" {
            self.mode = list::ViewMode::Table;
            self.flat = false;
        }
        if case == "project" {
            self.project = Some("observatory".into());
        }
        if case == "mixed" {
            Rc::make_mut(&mut self.collapsed).insert((None, Some("observatory".into())));
        }
        if case == "hidden" {
            self.set_status_filter(StatusFilter::Unhealthy, cx);
        }
        if case == "filter" {
            self.set_status_filter(StatusFilter::Running, cx);
        }
        if matches!(case, "search" | "none" | "focus" | "matching")
            && let Some(input) = &self.input
        {
            let text = match case {
                "search" => "atlas",
                "matching" => "observatory-grafana-1",
                "none" => "not-deployed",
                _ => "",
            };
            input.update(cx, |input, cx| {
                input.set_value(text, window, cx);
                input.focus(window, cx);
            });
            self.query = text.into();
        }
    }

    pub(crate) fn review_edit(&mut self, case: &str, window: &mut Window, cx: &mut Context<Self>) {
        match case {
            "diagnose" => {
                self.prepare_search(window, cx);
                self.query = "observatory".into();
                if let Some(input) = &self.input {
                    input.update(cx, |v, cx| v.set_value("observatory", window, cx));
                }
            }
            "inspector" => {
                if let Some(id) = self.state.containers().keys().next().cloned() {
                    self.open_detail(ContainerTarget::Marsa(id), cx);
                    self.set_tab(Tab::Inspect, cx);
                }
            }
            "close-inspector" => self.close_detail(cx),
            "search" => self.query = "worker-20".into(),
            "filter" => {
                self.query.clear();
                self.set_status_filter(StatusFilter::Running, cx);
            }
            "single" => {
                self.selected = Rc::new(self.state.containers().keys().take(1).cloned().collect())
            }
            "all" => self.selected = Rc::new(self.state.containers().keys().cloned().collect()),
            _ => self.prepare_search(window, cx),
        }
        cx.notify();
    }
    pub(crate) fn review_range(&mut self, cx: &mut Context<Self>) {
        let state = self.state.containers();
        let ids = state.keys().take(3).cloned().collect::<Vec<_>>();
        self.select_row(ids[0].clone(), true, false);
        self.select_row(ids[2].clone(), true, true);
        assert_eq!(self.selected.len(), 3);
        assert!(self.selected.contains(&ids[1]));
        self.set_status_filter(StatusFilter::Unhealthy, cx);
    }

    pub(crate) fn assert_context(&self) {
        assert_eq!(self.selected.len(), 3);
        assert!(self.filter == StatusFilter::Unhealthy);
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn review_predicate(
        &mut self,
        search: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = if search { "observatory" } else { "" };
        self.prepare_search(window, cx);
        if let Some(input) = &self.input {
            input.update(cx, |i, cx| i.replace_all(text, window, cx));
        }
        self.set_status_filter(
            if search {
                StatusFilter::All
            } else {
                StatusFilter::Running
            },
            cx,
        );
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn assert_predicate(&self, search: bool) {
        if search {
            assert_eq!(self.query, "observatory");
            assert!(self.filter == StatusFilter::All);
            assert!(self.review_visual_rows() > 0);
        } else {
            assert!(self.query.is_empty());
            self.assert_running_filter();
        }
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn assert_diagnosis(&self) {
        assert_eq!(self.query, "observatory");
        assert!(
            self.state
                .containers()
                .keys()
                .take(3)
                .all(|id| self.selected.contains(id))
        );
        self.assert_context();
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn assert_idle_tasks(&self) -> bool {
        assert!(self.services.is_none() && self._store_task.is_none());
        assert!(self.file_operation.is_none() && self.reveal_task.is_none());
        assert!(self.stream_tasks.is_empty() && !self.command_pending);
        assert!(self.input_subscription.is_some());
        !self._connection_timer.is_ready()
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn assert_inspector(&self, open: bool) {
        assert_eq!(self.focused.is_some(), open);
        assert_eq!(self.tab == Tab::Inspect, open);
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn assert_cards(&self, cards: bool) {
        assert_eq!(self.mode == list::ViewMode::Cards, cards);
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn review_visual_rows(&self) -> usize {
        self.viewport.rows
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn review_list_focus(&self) -> marsa_ui::gpui::FocusHandle {
        self.list_focus.clone()
    }

    #[cfg(feature = "design-preview")]
    pub(crate) fn review_offset(&self) -> f32 {
        -f32::from(self.list_scroll.0.borrow().base_handle.offset().y)
    }

    pub(crate) fn review_scroll(&self, index: usize) {
        self.list_scroll
            .scroll_to_item_strict(index, ScrollStrategy::Top);
    }
}

#[cfg(feature = "design-preview")]
impl ContainerView {
    // Only the explicit review fixture may change synthetic in-memory rows.
    // Connected views always submit through the normal service.
    pub(super) fn edit_fixture(
        &mut self,
        ids: &[ContainerId],
        action: Option<ContainerAction>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.services.is_some()
            || self.command_pending
            || ids.is_empty()
            || std::env::var("MARSA_REVIEW").as_deref() != Ok("interactive")
        {
            return false;
        }
        let mut state = self.state.clone();
        let mut rows = Vec::new();
        for (id, entry) in state.containers().iter() {
            let mut row = entry.clone();
            if ids.contains(id) {
                let Some(action) = action else {
                    continue;
                };
                row.state = match action {
                    ContainerAction::Stop => "exited",
                    ContainerAction::Pause => "paused",
                    ContainerAction::Start
                    | ContainerAction::Restart
                    | ContainerAction::Unpause => "running",
                }
                .into();
                if !matches!(action, ContainerAction::Unpause | ContainerAction::Pause) {
                    row.status.clone_from(&row.state);
                }
            }
            rows.push(row);
        }
        state.replace_containers(rows);
        self.replace_snapshot(state, cx);
        true
    }
}
