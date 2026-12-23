//! Native window lifecycle and app-owned menu actions.

use std::{cell::Cell, process::ExitCode, rc::Rc};

use gpui::{
    AnyWindowHandle, App, AppContext, Application, Bounds, Context, Entity, FocusHandle, Global,
    InteractiveElement, IntoElement, KeyBinding, Menu, MenuItem, ParentElement, QuitMode, Render,
    Styled, Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions, actions, div,
    point, px, size,
};
use gpui_component::{Root, Theme};
use marsa_l10n::{Locale, keys};

actions!(marsa, [CloseWindow, QuitMarsa]);

struct MarsaWindow<T> {
    focus: FocusHandle,
    view: Entity<T>,
    _activation: Subscription,
}

impl<T: Render> Render for MarsaWindow<T> {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.view.clone())
            .track_focus(&self.focus)
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
    }
}

type OpenWindow = Rc<dyn Fn(&mut App)>;
type OnReady = Box<dyn FnOnce(&mut App)>;

struct Launcher {
    open: OpenWindow,
    pending: Vec<OnReady>,
    workspace: Option<AnyWindowHandle>,
}

impl Global for Launcher {}

/// Activate the workspace, reopening it if needed, then run the requested action.
pub fn show_workspace(cx: &mut App, on_ready: impl FnOnce(&mut App) + 'static) {
    let Some(launcher) = cx.try_global::<Launcher>() else {
        return;
    };
    let workspace = launcher.workspace;
    let open = launcher.open.clone();
    if let Some(handle) = workspace
        && cx
            .update_window(handle, |_, window, cx| {
                window.activate_window();
                cx.activate(true);
            })
            .is_ok()
    {
        on_ready(cx);
        return;
    }
    // Dock and notification requests can arrive while GPUI is opening the same window.
    let launcher = cx.global_mut::<Launcher>();
    launcher.pending.push(Box::new(on_ready));
    if launcher.pending.len() == 1 {
        open(cx);
    }
}

/// Runs the desktop and keeps its notification observer alive until the app quits.
pub fn run<T: Render>(
    create: impl Fn(&mut Window, &mut App, Locale) -> Entity<T> + 'static,
) -> ExitCode {
    let locale = system_locale();
    let result = Rc::new(Cell::new(ExitCode::SUCCESS));
    let launch_result = Rc::clone(&result);
    let application = Application::with_platform(Rc::new(gpui_macos::MacPlatform::new(false)))
        .with_assets(super::assets::MarsaAssets)
        .with_quit_mode(QuitMode::Explicit);
    application.on_reopen(|cx| {
        show_workspace(cx, |_| {});
    });
    application.run(move |cx| {
        if let Err(error) = crate::assets::register_fonts(cx) {
            eprintln!("{error}");
        }
        gpui_component::init(cx);
        crate::direction::init(locale, cx);
        Theme::sync_system_appearance(None, cx);
        cx.bind_keys([
            KeyBinding::new("cmd-w", CloseWindow, None),
            KeyBinding::new("cmd-q", QuitMarsa, None),
        ]);
        cx.on_action(|_: &QuitMarsa, cx| cx.quit());

        let create = Rc::new(create);
        cx.set_global(Launcher {
            open: Rc::new(move |cx| {
                launch_window(create.clone(), cx, locale, launch_result.clone());
            }),
            pending: Vec::new(),
            workspace: None,
        });
        update_workspace_locale(locale, cx);
        show_workspace(cx, |_| {});
    });
    result.get()
}

pub(super) fn update_workspace_locale(locale: Locale, cx: &mut App) {
    let Some(launcher) = cx.try_global::<Launcher>() else {
        return;
    };
    let workspace = launcher.workspace;
    let title = keys::GUI_WINDOW_TITLE.text(locale);
    cx.set_menus([Menu::new(title).items([
        MenuItem::action(keys::GUI_WINDOW_CLOSE.text(locale), CloseWindow),
        MenuItem::action(keys::GUI_WINDOW_QUIT.text(locale), QuitMarsa),
    ])]);
    if let Some(handle) = workspace {
        cx.defer(move |cx| {
            let _ = cx.update_window(handle, |_, window, _| window.set_window_title(title));
        });
    }
}

fn launch_window<T: Render>(
    create: Rc<impl Fn(&mut Window, &mut App, Locale) -> Entity<T> + 'static>,
    cx: &mut App,
    locale: Locale,
    launch_result: Rc<Cell<ExitCode>>,
) {
    let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(960.0), px(600.0))),
        titlebar: Some(TitlebarOptions {
            title: Some(keys::GUI_WINDOW_TITLE.text(locale).into()),
            appears_transparent: true,
            // Matches compact centering: shell inset 8 + (88 − 54) / 2.
            traffic_light_position: Some(point(px(25.), px(22.))),
        }),
        ..WindowOptions::default()
    };
    let opening = cx.open_window(options, move |window, cx| {
        let view = create(window, cx, locale);
        let content = cx.new(|cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            let activation = cx.observe_window_activation(window, |_, window, cx| {
                if window.is_window_active() {
                    gpui_base::apply_system_reduce_motion(cx);
                }
            });
            MarsaWindow {
                focus,
                view,
                _activation: activation,
            }
        });
        cx.new(|cx| Root::new(content, window, cx))
    });
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            let launcher = cx.global_mut::<Launcher>();
            let pending = std::mem::take(&mut launcher.pending);
            match opened {
                Ok(handle) => {
                    launcher.workspace = Some(handle.into());
                    cx.activate(true);
                    for on_ready in pending {
                        on_ready(cx);
                    }
                }
                Err(error) => {
                    eprintln!("{}", keys::GUI_WINDOW_OPEN_FAILED.text(locale));
                    eprintln!("{error}");
                    if launcher.workspace.is_none() {
                        launch_result.set(ExitCode::FAILURE);
                        cx.quit();
                    }
                }
            }
        });
    })
    .detach();
}

fn system_locale() -> Locale {
    match sys_locale::get_locale().as_deref() {
        Some(tag) if tag.split('-').next() == Some("ar") => Locale::Arabic,
        _ => Locale::EnglishUs,
    }
}
