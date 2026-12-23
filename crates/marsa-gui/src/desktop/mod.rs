//! Native workspace, window commands and screen routing.

use crate::screens::workspace::{self, PREVIEW};
use marsa_ui::gpui::prelude::FluentBuilder as _;
mod appearance;
mod background;
mod environment;
mod environment_health;
mod overview;
#[cfg(feature = "qualification")]
pub(crate) mod review;

use marsa_ui::gpui_component::scroll::ScrollableElement as _;
mod navigation;
mod notifications;
mod onboarding;
mod palette;
mod session;
mod sidebar;
pub(crate) mod status;
pub(crate) mod toast;

use marsa_ui::gui_keys as gui;
use std::{collections::VecDeque, sync::Arc};

use marsa_client::api::EngineState;
use marsa_ui::{
    ColorToken, Locale, Palette,
    gpui::{
        self, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
        KeyBinding, ParentElement, Pixels, Render, ScrollHandle, StatefulInteractiveElement,
        Styled, Subscription, Task, WeakFocusHandle, Window, WindowAppearance, actions, div, px,
    },
    gpui_component::{
        IconName,
        button::{Button, ButtonVariants},
        input::InputState,
    },
    preferences::{AccentColor, DisplaySettings, Language, Theme},
    tokens::typography::{Role, rem_size},
};

use crate::{
    screens::{
        common::{ScreenContext, align, color, row},
        containers::ContainerView,
        external_inventory::{Environment, ExternalWorkspace, Workspaces},
        resources::{self, ResourceKind, ResourcesView},
        system::{OpenRoute, SelectContext, SystemView},
    },
    services::{EngineAction, Services},
    store::AppState,
};
pub(crate) use navigation::Route;

/// View controls send only presentation values. The shell merges these into
/// the active draft so stale menu state cannot change the environment or theme.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(no_json)]
pub(crate) struct ChangeResourceView(pub marsa_ui::preferences::WorkspacePreferences);

actions!(
    marsa,
    [
        OpenCommandPalette,
        EditAppearance,
        ChooseWorkspace,
        EditOverview,
        FindContainers,
        ToggleSidebar,
        CloseCommandPalette,
        StartEngineFromScreen,
        NavigateToContainers,
        NavigateToDisk,
        NavigateToSettings,
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    if PREVIEW {
        cx.bind_keys([
            KeyBinding::new("cmd-alt-s", ChooseWorkspace, Some("MarsaDesktop")),
            KeyBinding::new("cmd-alt-a", EditAppearance, Some("MarsaDesktop")),
            KeyBinding::new("cmd-f", FindContainers, Some("MarsaDesktop")),
            KeyBinding::new("cmd-b", ToggleSidebar, Some("MarsaDesktop")),
        ]);
    }
    cx.bind_keys([
        KeyBinding::new("cmd-k", OpenCommandPalette, Some("MarsaDesktop")),
        KeyBinding::new("escape", CloseCommandPalette, Some("MarsaDesktop")),
        KeyBinding::new("cmd-1", NavigateToContainers, Some("MarsaDesktop")),
        KeyBinding::new("cmd-6", NavigateToDisk, Some("MarsaDesktop")),
        KeyBinding::new("cmd-,", NavigateToSettings, Some("MarsaDesktop")),
    ]);
}

pub(crate) struct Desktop {
    route: Route,
    overview: overview::Overview,
    health_alerts: environment_health::HealthAlerts,
    notifications: notifications::Notifications,
    focus: FocusHandle,
    collapsed: bool,
    intro: Option<status::Intro>,
    options: marsa_ui::preferences::WorkspacePreferences,
    editor: Option<appearance::Editor>,
    profile_notice: Option<marsa_ui::TextKey>,
    locale: Locale,
    system_locale: Locale,
    palette: Palette,
    themed_palette: Option<(Palette, Locale, DisplaySettings)>,
    container_locale: Locale,
    controls_layout: Option<(Locale, Pixels, bool)>,
    appearance_preference: Theme,
    accent: AccentColor,
    display: DisplaySettings,
    state: AppState,
    external_inventory: Workspaces,
    #[cfg(all(feature = "qualification", feature = "design-preview"))]
    initial_socket: Option<String>,
    environment: Entity<Environment>,
    _context_subscription: Subscription,
    _context_picker_subscription: Subscription,
    _appearance_subscription: Subscription,
    services: Option<Arc<Services>>,
    history: VecDeque<EngineState>,
    containers: Entity<ContainerView>,
    resources: Entity<ResourcesView>,
    system: Entity<SystemView>,
    query: Entity<InputState>,
    palette_open: bool,
    bell_focus: FocusHandle,
    picker_focus: FocusHandle,
    palette_focus: FocusHandle,
    palette_previous_focus: Option<WeakFocusHandle>,
    palette_index: usize,
    palette_scroll: ScrollHandle,
    _subscription: Subscription,
    _search_subscription: Subscription,
    _resource_subscription: marsa_ui::gpui::Subscription,
    _route_subscription: Subscription,
    _store: Option<Task<()>>,
    setup_probe: Option<Task<()>>,
    _inventory_refresh: Option<Task<()>>,
    auto_start_task: Option<Task<()>>,
    onboarding: Option<onboarding::Setup>,
    setup_task: Option<Task<()>>,
    setup_complete: bool,
    auto_start_pending: bool,
}

impl Desktop {
    pub(crate) fn new(window: &mut Window, locale: Locale, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let initial_focus = focus.clone();
        window.on_next_frame(move |window, cx| initial_focus.focus(window, cx));
        #[cfg(all(feature = "qualification", feature = "design-preview"))]
        if review::live() {
            return review::external(window, locale, focus, cx);
        }
        let services = session::attach(window, locale, cx);
        Self::compose(window, locale, services, focus, cx)
    }

    fn compose(
        window: &mut Window,
        locale: Locale,
        services: Option<Arc<Services>>,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        let accent = AccentColor::default();
        let palette = palette_for(window, Theme::System).with_accent(accent);
        let intro = if PREVIEW {
            status::Intro::claim(cx)
        } else {
            None
        };
        if intro.is_some() {
            cx.observe_window_activation(window, |this, window, cx| {
                this.update_intro(window, cx);
            })
            .detach();
            cx.observe_window_visibility(window, |this, _, window, cx| {
                this.update_intro(window, cx);
            })
            .detach();
        }
        if PREVIEW && services.is_some() {
            cx.observe_window_visibility(window, |this, visible, _, cx| {
                if !visible.is_visible() {
                    this.suspend_overview(cx);
                    this.monitor_environment_health(false, cx);
                }
                cx.notify();
            })
            .detach();
        }
        let _appearance_subscription = cx.observe_window_appearance(window, |this, window, cx| {
            if this.appearance_preference == Theme::System {
                this.sync_appearance(window, cx);
                window.refresh();
                cx.notify();
            }
        });
        #[cfg(all(feature = "qualification", feature = "design-preview"))]
        let isolated = review::live();
        #[cfg(not(all(feature = "qualification", feature = "design-preview")))]
        let isolated = false;
        let environment = cx.new(|_| {
            if isolated {
                Environment::Marsa
            } else {
                Environment::load()
            }
        });
        let _context_subscription = cx.observe(&environment, move |this, environment, cx| {
            if !isolated {
                environment.read(cx).save();
            }
            this.notifications = Default::default();
            let selection = environment.read(cx).clone();
            this.resources
                .update(cx, |view, _| view.switch_environment());
            this.palette_index = 0;
            this.system.update(cx, |view, cx| {
                view.change_environment(selection, cx);
                view.refresh_external_inventory(cx);
            });
            cx.notify();
        });
        let containers = cx.new(|cx| {
            ContainerView::new(services.clone(), locale, palette, environment.clone(), cx)
        });
        let resources = cx.new(|cx| ResourcesView::new(window, cx));
        cx.observe(&resources, |this, _, cx| {
            if this.route == Route::Compose {
                cx.notify();
            }
        })
        .detach();
        let selection = environment.read(cx).clone();
        let system = cx.new(|cx| SystemView::new(services.clone(), selection, window, cx));
        let _context_picker_subscription =
            cx.subscribe(&system, |this, _, SelectContext(selection), cx| {
                this.select_environment(selection.clone(), cx);
            });
        let query = cx.new(|cx| InputState::new(window, cx));
        let _resource_subscription = cx.subscribe(
            &resources,
            |this, _, crate::screens::resources::ExternalResourcesChanged, cx| {
                this.system
                    .update(cx, |view, cx| view.refresh_external_inventory(cx));
            },
        );
        let _route_subscription = cx.subscribe(&system, |this, _, OpenRoute(route), cx| {
            this.navigate(*route, cx);
        });
        let _subscription = cx.observe(&system, move |this, system, cx| {
            let preferences = system.read(cx).preferences();
            if !PREVIEW {
                this.accent = system.read(cx).accent();
            }
            this.display = system.read(cx).display_settings();
            let log_settings = system.read(cx).log_settings();
            this.containers.update(cx, |view, cx| {
                view.set_log_settings(log_settings, cx);
                view.set_display_settings(this.display, cx);
            });
            this.resources
                .update(cx, |view, cx| view.set_log_settings(log_settings, cx));
            let config_sets = system.read(cx).config_sets();
            if this.containers.read(cx).config_sets() != config_sets {
                let config_sets = config_sets.to_vec();
                this.containers
                    .update(cx, |view, _| view.set_config_sets(config_sets));
            }
            let inventory = system.read(cx).external_inventory();
            if !Arc::ptr_eq(&this.external_inventory, inventory) {
                this.external_inventory = inventory.clone();
                #[cfg(all(feature = "qualification", feature = "design-preview"))]
                if this.environment.read(cx).includes_marsa()
                    && let Some(item) =
                        review::initial_match(&mut this.initial_socket, inventory.iter(), |w| {
                            w.endpoint.socket()
                        })
                {
                    this.select_environment(Environment::from(item.as_ref()), cx);
                }
                this.containers.update(cx, |view, cx| {
                    view.set_external_inventory(this.external_inventory.clone(), cx);
                });
            }

            if this.onboarding.is_none()
                && let Some((language, theme)) = preferences
            {
                this.appearance_preference = theme;
                let locale = match language {
                    Language::System => this.system_locale,
                    Language::English => Locale::EnglishUs,
                    Language::Arabic => Locale::Arabic,
                };
                if locale != this.locale {
                    this.locale = locale;
                    marsa_ui::direction::set_locale(locale, cx);
                }
            }
            cx.notify();
        });
        system.update(cx, |view, cx| view.refresh_external_inventory(cx));
        let mut state = AppState::default();
        let store = services.as_ref().map(|services| {
            let mut selection = services.store().select(|state| state.clone());
            state = selection.current().clone();
            system.update(cx, |view, cx| view.observe(state.daemon(), cx));
            cx.spawn(async move |this, cx| {
                while let Some(state) = selection.changed().await {
                    if this
                        .update(cx, |this, cx| {
                            let before = this.engine();
                            let daemon_changed = this.state.daemon() != state.daemon();
                            let inventory_changed = this.environment.read(cx).includes_marsa()
                                && route_inventory_changed(
                                    this.route,
                                    this.palette_open,
                                    &this.state,
                                    state,
                                );
                            this.state = state.clone();
                            if inventory_changed && this.route == Route::Overview {
                                this.overview.sync_inventory(state);
                            }
                            if let Some(current) =
                                this.engine().filter(|current| Some(*current) != before)
                            {
                                if this.history.len() == 64 {
                                    this.history.pop_front();
                                }
                                this.history.push_back(current);
                            }
                            if daemon_changed {
                                let observed = this.state.daemon().cloned();
                                this.system
                                    .update(cx, |view, cx| view.observe(observed.as_ref(), cx));
                            }
                            if daemon_changed || inventory_changed {
                                cx.notify();
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
        let _search_subscription = palette::observe_query(&query, window, cx);
        Self {
            route: Route::Overview,
            overview: overview::Overview::default(),
            health_alerts: environment_health::HealthAlerts::default(),
            notifications: Default::default(),
            focus,
            collapsed: false,
            intro,
            options: Default::default(),
            editor: None,
            profile_notice: None,
            locale,
            system_locale: locale,
            palette,
            themed_palette: None,
            container_locale: locale,
            controls_layout: None,
            appearance_preference: Theme::System,
            accent,
            display: DisplaySettings::default(),
            state,
            external_inventory: Arc::from([]),
            #[cfg(all(feature = "qualification", feature = "design-preview"))]
            initial_socket: None,
            environment,
            _context_subscription,
            _context_picker_subscription,
            _appearance_subscription,
            services,
            history: VecDeque::new(),
            containers,
            resources,
            system,
            query,
            palette_open: false,
            bell_focus: cx.focus_handle(),
            picker_focus: cx.focus_handle(),
            palette_focus: cx.focus_handle(),
            palette_previous_focus: None,
            palette_index: 0,
            palette_scroll: ScrollHandle::new(),
            _subscription,
            _search_subscription,
            _resource_subscription,
            _route_subscription,
            _store: store,
            setup_probe: None,
            _inventory_refresh: None,
            auto_start_task: None,
            onboarding: None,
            setup_task: None,
            setup_complete: false,
            auto_start_pending: true,
        }
    }

    fn update_intro(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(intro) = &self.intro else { return };
        // A window may be inactive while being created. Once playback has
        // begun, losing visibility or focus retires it for this app session.
        if matches!(intro, status::Intro::Playing { .. })
            && !(window.is_visible() && window.is_window_active())
        {
            self.intro = None;
        }
        cx.notify();
    }

    fn navigation_constrained(&self, window: &Window) -> bool {
        PREVIEW
            && workspace::layouts::layout(self.options.design).icons_only(
                f32::from(window.viewport_size().width),
                self.display.ui_font_size != marsa_ui::preferences::UiFontSize::Default,
                Route::WORKSPACE.len() + Route::SYSTEM.len(),
            )
    }

    fn toggle_navigation(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.navigation_constrained(window) || (PREVIEW && self.editor_saving()) {
            return;
        }
        self.collapsed = !self.collapsed;
        if PREVIEW {
            self.options.set_collapsed(self.collapsed);
            workspace::set_columns(self.options, cx);
            self.save_display(cx);
        }
        cx.notify();
    }

    fn engine(&self) -> Option<EngineState> {
        self.state.engine().map(|engine| engine.state())
    }

    fn prepare_auto_start(&mut self, cx: &mut Context<Self>) {
        if self.state.daemon().is_none() {
            self.setup_probe = None;
            return;
        }
        if !self.setup_complete && self.setup_probe.is_none() {
            self.setup_probe = self
                .services
                .as_deref()
                .map(|services| onboarding::probe(services, cx));
        }
        if !self.auto_start_pending || !self.setup_complete || self.onboarding.is_some() {
            return;
        }
        let Some(state) = self
            .engine()
            .filter(|state| *state != EngineState::Unspecified)
        else {
            return;
        };
        self.auto_start_pending = false;
        if state != EngineState::Stopped || !self.environment.read(cx).includes_marsa() {
            return;
        }
        let Some(services) = &self.services else {
            return;
        };
        let Ok(request_id) = marsa_client::request_id() else {
            return;
        };
        let mut pending = services.dispatch(crate::services::Command::Engine {
            action: EngineAction::Start,
            request_id,
        });
        self.auto_start_task = Some(cx.spawn(async move |desktop, cx| {
            let _ = pending.result().await;
            let _ = desktop.update(cx, |desktop, _| desktop.auto_start_task = None);
        }));
    }

    fn active_workspace(&self, cx: &App) -> Option<&ExternalWorkspace> {
        let environment = self.environment.read(cx);
        self.external_inventory
            .iter()
            .find(|workspace| workspace.reachable && environment.includes_external(workspace))
            .map(Arc::as_ref)
    }

    fn context_engine(&self, cx: &App) -> Option<EngineState> {
        if self.environment.read(cx).includes_marsa() {
            return self.engine();
        }
        if PREVIEW && self.route == Route::Overview && self.overview.disconnected() {
            return Some(EngineState::Failed);
        }
        Some(if self.active_workspace(cx).is_some() {
            EngineState::Ready
        } else if self.system.read(cx).external_inventory_pending() {
            EngineState::Starting
        } else {
            EngineState::Failed
        })
    }

    fn context_status_text(&self, state: Option<EngineState>, cx: &App) -> &'static str {
        if !self.environment.read(cx).includes_marsa() {
            return match state {
                Some(EngineState::Ready) => gui::GUI_ENVIRONMENT_CONNECTED.text(self.locale),
                Some(EngineState::Starting) => gui::GUI_ENVIRONMENT_CHECKING.text(self.locale),
                _ => gui::GUI_DESKTOP_UNAVAILABLE.text(self.locale),
            };
        }
        status::text(self.locale, state)
    }

    fn select_environment(&mut self, environment: Environment, cx: &mut Context<Self>) {
        self.environment.update(cx, |current, cx| {
            if *current != environment {
                *current = environment;
                cx.notify();
            }
        });
    }

    fn open_contexts(&mut self, cx: &mut Context<Self>) {
        self.system
            .update(cx, |system, cx| system.select_docker_settings(cx));
        self.navigate(Route::Settings, cx);
    }

    fn navigate(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.route == Route::Containers {
            self.containers.update(cx, |view, cx| view.leave(cx));
        }
        if matches!(
            self.route,
            Route::Images | Route::Volumes | Route::Networks | Route::Compose
        ) {
            self.resources.update(cx, |view, _| view.leave());
        }
        self.notifications.open = false;
        self.route = route;
        self._inventory_refresh = self
            .services
            .as_ref()
            .filter(|_| {
                self.environment.read(cx).includes_marsa()
                    && matches!(self.engine(), Some(EngineState::Ready | EngineState::Idle))
                    && matches!(
                        route,
                        Route::Containers
                            | Route::Images
                            | Route::Volumes
                            | Route::Networks
                            | Route::Compose
                    )
            })
            .map(|services| {
                let mut refresh = services.refresh();
                cx.spawn(async move |_, _| {
                    let _ = refresh.result().await;
                })
            });
        self.palette_open = false;
        self.palette_previous_focus = None;
        self.system.update(cx, |view, cx| {
            view.enter(route, cx);
            if matches!(
                route,
                Route::Overview
                    | Route::Containers
                    | Route::Images
                    | Route::Volumes
                    | Route::Networks
                    | Route::Compose
                    | Route::Machine
                    | Route::Disk
                    | Route::Activity
                    | Route::Reports
            ) {
                view.refresh_external_inventory(cx);
            }
        });
        cx.notify();
    }

    fn request_engine(
        &mut self,
        action: EngineAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.environment.read(cx).includes_marsa() {
            return;
        }
        self.auto_start_pending = false;
        self.palette_open = false;
        self.palette_previous_focus = None;
        self.system.update(cx, |view, cx| {
            view.engine(action, self.locale, self.palette, window, cx)
        });
        cx.notify();
    }

    fn sync_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut palette = palette_for(window, self.appearance_preference).with_accent(self.accent);
        if PREVIEW && let Some(raw) = self.options.custom_accent {
            palette = palette.with_custom_accent(raw);
        }
        if self.themed_palette != Some((palette, self.locale, self.display)) {
            self.themed_palette = Some((palette, self.locale, self.display));
            self.resources
                .update(cx, |view, cx| view.set_locale(self.locale, window, cx));
            palette.apply_to_components(self.locale, self.display, cx);
            if PREVIEW {
                palette.apply_workspace_controls(cx);
            }
        }
        if palette != self.palette || self.container_locale != self.locale {
            self.palette = palette;
            self.container_locale = self.locale;
            self.containers.update(cx, |view, cx| {
                view.set_appearance(self.locale, palette, window, cx)
            });
        }
    }
}

/// Move the native scroll track into the existing logical page inset.
/// GPUI overlays a 16 px hit target. The extra viewport width and content
/// padding cancel exactly, so controls line up with the fixed header.
fn inset_scroll(id: &'static str, content: impl IntoElement, inset: f32, cx: &App) -> gpui::Div {
    use marsa_ui::direction::LogicalStyle as _;
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .margin_end(px(-inset), cx)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .padding_end(px(inset), cx)
                .child(content)
                .overflow_y_scrollbar()
                .id(id),
        )
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let controls_layout = (self.locale, window.viewport_size().width, self.collapsed);
        if self.controls_layout != Some(controls_layout) {
            self.controls_layout = Some(controls_layout);
            marsa_ui::direction::position_window_controls(window, self.locale, self.collapsed);
        }
        window.set_rem_size(px(rem_size(self.display.ui_font_size)));
        self.sync_appearance(window, cx);
        let palette = self.palette;
        if PREVIEW && let Some(selector) = self.style_selector(window, cx) {
            self.intro = None;
            self.suspend_overview(cx);
            self.notifications.open = false;
            self.monitor_environment_health(false, cx);
            return div()
                .id("style-preview")
                .size_full()
                .text_color(color(palette, ColorToken::TextPrimary))
                .bg(appearance::background(palette, self.options))
                .key_context("MarsaDesktop")
                .on_action(cx.listener(|this, _: &CloseCommandPalette, window, cx| {
                    this.dismiss_editor(false, window, cx);
                }))
                .child(workspace::controls::reveal(
                    div().size_full().child(selector),
                    "style-picker",
                ))
                .into_any_element();
        }
        self.prepare_auto_start(cx);
        if PREVIEW && self.services.is_some() && !window.is_visible() {
            self.suspend_overview(cx);
        } else {
            self.prepare_overview(cx);
        }
        self.monitor_environment_health(window.is_visible(), cx);
        let route = self.route;
        let local = self.environment.read(cx).includes_marsa();
        let failed = local
            && matches!(route, Route::Machine | Route::Containers)
            && self.engine() == Some(EngineState::Failed);
        let lima = (matches!(route, Route::Machine | Route::Overview) && !local)
            .then(|| {
                let selection = self.environment.read(cx);
                self.external_inventory
                    .iter()
                    .find(|workspace| selection.includes_external(workspace))
                    .and_then(|workspace| self.system.read(cx).lima_machine_instance(workspace))
            })
            .flatten();
        if matches!(route, Route::Machine | Route::Overview) {
            self.system.update(cx, |system, cx| {
                system.prepare_lima_machine(lima, window, cx)
            });
        }
        if PREVIEW && self.collapsed != self.options.collapsed {
            self.options.set_collapsed(self.collapsed);
            workspace::set_columns(self.options, cx);
        }
        let (top, sidebar) = sidebar::render(self, window, cx);
        let screen = ScreenContext {
            locale: self.locale,
            palette,
            display: self.display,
            state: &self.state,
            services: self.services.as_ref(),
        };
        let layout = workspace::layouts::layout(self.options.design);
        let panel = self.appearance_panel(window, cx);
        let docked = panel.is_some() && window.viewport_size().width >= px(1350.);
        if PREVIEW {
            workspace::set_docked(docked, cx);
        }
        let header = row(self.locale)
            .justify_between()
            .gap_3()
            .child(
                align(div().flex_1(), self.locale)
                    .id("desktop-titlebar")
                    .on_click(|click, window, _| {
                        // Double-clicking the header zooms the window, matching
                        // the native title-bar behaviour the transparent
                        // titlebar otherwise hides.
                        if let marsa_ui::gpui::ClickEvent::Mouse(mouse) = click
                            && mouse.up.click_count == 2
                        {
                            window.titlebar_double_click();
                        }
                    })
                    .child(
                        screen
                            .typography(Role::Title)
                            .apply(div())
                            .child(if failed {
                                gui::GUI_SYSTEM_ENGINE_FAILED_TITLE.text(self.locale)
                            } else {
                                route.name(self.locale)
                            }),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(color(palette, ColorToken::TextMuted))
                            .child(if failed {
                                gui::GUI_SYSTEM_ENGINE_FAILED_SUBTITLE.text(self.locale)
                            } else if route == Route::Machine {
                                gui::GUI_SYSTEM_MACHINE_ENVIRONMENT_DESCRIPTION.text(self.locale)
                            } else {
                                route.description(self.locale)
                            }),
                    ),
            )
            .child(
                Button::new("desktop-search")
                    .ghost()
                    .size(px(36.))
                    .p_0()
                    .bg(color(palette, ColorToken::GlassControl))
                    .accessibility_label(gui::GUI_DESKTOP_SEARCH_COMMANDS.text(self.locale))
                    .tooltip(gui::GUI_DESKTOP_SEARCH_K.text(self.locale))
                    .child(IconName::Search)
                    .on_click(cx.listener(|this, _, window, cx| this.open_palette(window, cx))),
            );

        let header = if PREVIEW {
            let title = if failed {
                gui::GUI_SYSTEM_ENGINE_FAILED_TITLE.text(self.locale)
            } else {
                route.name(self.locale)
            };
            let actions = if route == Route::Overview {
                self.overview_actions(&screen, cx)
            } else {
                div()
            };
            workspace::page_header(&screen, title, None, actions)
        } else {
            header
        };
        let mut owns_scroll = false;
        let view = if route == Route::Overview {
            self.overview_screen(&screen, window, cx).into_any_element()
        } else if failed {
            self.system.update(cx, |view, cx| {
                view.failed_engine(&screen, cx).into_any_element()
            })
        } else if route == Route::Reports || (route == Route::Activity && !local) {
            let endpoint = self
                .active_workspace(cx)
                .map(|workspace| workspace.endpoint.clone());
            self.system.update(cx, |system, cx| {
                system
                    .environment_observations_page(
                        route == Route::Reports,
                        local,
                        endpoint,
                        &screen,
                        cx,
                    )
                    .into_any_element()
            })
        } else if !local
            && (self.active_workspace(cx).is_none() && route != Route::Settings
                || matches!(
                    route,
                    Route::Overview | Route::Machine | Route::Activity | Route::Disk
                ))
        {
            self.external_screen(route, &screen, cx).into_any_element()
        } else {
            match route {
                Route::Containers => {
                    owns_scroll = true;
                    self.containers.clone().into_any_element()
                }
                Route::Images | Route::Volumes | Route::Networks | Route::Compose => {
                    owns_scroll = true;
                    let kind = match route {
                        Route::Images => ResourceKind::Images,
                        Route::Volumes => ResourceKind::Volumes,
                        Route::Networks => ResourceKind::Networks,
                        _ => ResourceKind::Compose,
                    };
                    resources::render(
                        &screen,
                        kind,
                        &self.resources,
                        &self.external_inventory,
                        &self.environment,
                        self.system.read(cx).compose_template(),
                        cx,
                    )
                    .into_any_element()
                }
                _ => {
                    owns_scroll = route == Route::Settings;
                    self.system.update(cx, |system, cx| {
                        system
                            .render_route(
                                route,
                                &screen,
                                &self.history,
                                window.viewport_size().width
                                    < px(if self.collapsed { 840. } else { 980. }),
                                cx,
                            )
                            .into_any_element()
                    })
                }
            }
        };
        let toast = self
            .resources
            .update(cx, |view, cx| view.toast(&screen, cx))
            .or_else(|| self.containers.update(cx, |view, cx| view.toast(cx)))
            .or_else(|| self.system.update(cx, |view, cx| view.toast(&screen, cx)));
        let content = div()
            .id(("screen", route as usize))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(view);
        let content = if owns_scroll {
            content.overflow_hidden().into_any_element()
        } else if PREVIEW && route == Route::Overview {
            inset_scroll(
                "overview-scroll",
                content.flex_none(),
                workspace::density(cx).inset(),
                cx,
            )
            .into_any_element()
        } else {
            content.overflow_y_scrollbar().into_any_element()
        };
        // Match the traffic-light band so page titles clear the titlebar controls.
        let main = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_3()
            .pt(px(20.))
            .px_4()
            .pb_4()
            .when(PREVIEW, |main| {
                main.px(px(workspace::density(cx).inset()))
                    .pt(px(18.))
                    .when(layout.page.dense_header, |el| el.pt_2().pb_1())
                    .rounded(px(marsa_ui::tokens::workspace::page_radius(
                        self.options.corners,
                    )))
                    .overflow_hidden()
                    .bg(color(palette, ColorToken::Workspace))
            })
            .children((route != Route::Containers || failed).then_some(header))
            .child(content);
        screen
            .typography(Role::Body)
            .apply(div().id("marsa-desktop"))
            .track_focus(&self.focus)
            .key_context("MarsaDesktop")
            .tab_group()
            .when(PREVIEW, |page| {
                page.on_action(
                    cx.listener(|this, _: &EditOverview, window, cx| {
                        this.edit_overview(window, cx)
                    }),
                )
                .on_action(cx.listener(|this, _: &ChooseWorkspace, window, cx| {
                    this.select_style(false, window, cx)
                }))
                .on_action(
                    cx.listener(|this, change: &ChangeResourceView, window, cx| {
                        use marsa_ui::gpui_component::WindowExt as _;
                        if this.route != Route::Containers
                            || this.palette_open
                            || this.editor_saving()
                            || this.onboarding.is_some()
                            || window.has_active_dialog(cx)
                        {
                            return;
                        }
                        let mut next = this.current_options(cx);
                        next.containers = change.0.containers;
                        next.compact = change.0.compact;
                        next.show_id = change.0.show_id;
                        next.show_age = change.0.show_age;
                        next.show_ports = change.0.show_ports;
                        this.apply_options(next, window, cx);
                        this.save_display(cx);
                    }),
                )
                .on_action(cx.listener(|this, _: &EditAppearance, window, cx| {
                    this.edit_appearance(window, cx)
                }))
                .on_action(cx.listener(|this, _: &ToggleSidebar, window, cx| {
                    use marsa_ui::gpui_component::WindowExt as _;
                    if !this.palette_open
                        && this.onboarding.is_none()
                        && !window.has_active_dialog(cx)
                    {
                        this.toggle_navigation(window, cx);
                    }
                }))
            })
            .when(PREVIEW, |page| {
                page.on_action(cx.listener(|this, _: &FindContainers, window, cx| {
                    use marsa_ui::gpui_component::WindowExt as _;
                    if this.route == Route::Containers
                        && !this.palette_open
                        && !window.has_active_dialog(cx)
                        && this.onboarding.is_none()
                    {
                        this.containers
                            .update(cx, |view, cx| view.focus_search(window, cx));
                    } else {
                        cx.propagate();
                    }
                }))
            })
            .on_action(cx.listener(|this, _: &OpenCommandPalette, window, cx| {
                if this.onboarding.is_none() {
                    this.open_palette(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CloseCommandPalette, window, cx| {
                if this.editor.is_some() && !this.palette_open {
                    this.dismiss_editor(false, window, cx);
                } else if this.onboarding.is_some() {
                    this.dismiss_setup(cx);
                } else {
                    this.close_palette(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &StartEngineFromScreen, window, cx| {
                this.request_engine(EngineAction::Start, window, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateToContainers, window, cx| {
                this.close_palette(window, cx);
                if PREVIEW {
                    this.focus.focus(window, cx);
                }
                this.navigate(Route::Containers, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateToDisk, window, cx| {
                this.close_palette(window, cx);
                if PREVIEW {
                    this.focus.focus(window, cx);
                }
                this.navigate(Route::Disk, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateToSettings, window, cx| {
                this.close_palette(window, cx);
                if PREVIEW {
                    this.focus.focus(window, cx);
                }
                this.navigate(Route::Settings, cx);
            }))
            .size_full()
            .relative()
            .bg(color(palette, ColorToken::BgCanvas))
            .when(!PREVIEW, |page| {
                page.child(background::render(palette, self.accent))
            })
            .when(PREVIEW, |page| {
                page.bg(appearance::background(palette, self.options))
                    .children(appearance::wave(palette, self.options, 1.))
            })
            .text_color(color(palette, ColorToken::TextPrimary))
            .child(if self.onboarding.is_some() {
                self.setup_view(cx).into_any_element()
            } else {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .p_2()
                    .children(top)
                    .child(
                        row(self.locale)
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .items_start()
                            .children(sidebar)
                            .child(main)
                            .children(panel.map(|p| {
                                use marsa_ui::direction::LogicalStyle as _;
                                let p = p.when(!docked, |p| {
                                    p.absolute()
                                        .inset_end(px(8.), cx)
                                        .top_0()
                                        .bottom_0()
                                        .shadow_lg()
                                        .border_1()
                                        .border_color(color(palette, ColorToken::BorderSubtle))
                                        .occlude()
                                });
                                workspace::controls::reveal(p, "appearance-panel")
                            })),
                    )
                    .into_any_element()
            })
            .children(self.onboarding.is_none().then_some(toast).flatten())
            .children(self.palette_open.then(|| self.command_palette(cx)))
            .children(self.profile_notice.map(|key| {
                toast::render(
                    "preview-profile",
                    self.locale,
                    self.palette,
                    toast::Tone::Warning,
                    key.text(self.locale),
                    Some(
                        toast::dismiss_button("dismiss-profile", self.locale, self.palette)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.profile_notice = None;
                                cx.notify();
                            })),
                    ),
                    cx,
                )
            }))
            .into_any_element()
    }
}

fn palette_for(window: &Window, preference: Theme) -> Palette {
    use marsa_ui::tokens::Appearance;
    let appearance = match window.appearance() {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Appearance::Dark,
        _ => Appearance::Light,
    };
    Palette::resolve(preference, appearance)
}

fn route_inventory_changed(
    route: Route,
    palette_open: bool,
    before: &AppState,
    after: &AppState,
) -> bool {
    let containers_changed = || !Arc::ptr_eq(&before.containers(), &after.containers());
    let images_changed = || !Arc::ptr_eq(&before.images(), &after.images());
    let volumes_changed = || !Arc::ptr_eq(&before.volumes(), &after.volumes());
    let networks_changed = || !Arc::ptr_eq(&before.networks(), &after.networks());
    let projects_changed = || !Arc::ptr_eq(&before.compose_projects(), &after.compose_projects());

    if route == Route::Overview {
        return before.has_docker_inventory() != after.has_docker_inventory()
            || containers_changed()
            || images_changed()
            || volumes_changed()
            || networks_changed();
    }
    if palette_open || route == Route::Reports {
        return containers_changed()
            || images_changed()
            || volumes_changed()
            || networks_changed()
            || projects_changed();
    }
    match route {
        Route::Images => containers_changed() || images_changed(),
        Route::Volumes => containers_changed() || volumes_changed(),
        Route::Networks => containers_changed() || networks_changed(),
        Route::Compose => containers_changed() || projects_changed(),
        // Containers has its own narrower store subscription.
        _ => false,
    }
}

#[cfg(test)]
mod state_tests {
    use marsa_client::docker::{DockerInventory, VolumeSummary};

    use super::*;

    #[test]
    fn a_loaded_empty_inventory_invalidates_overview_with_the_palette_open() {
        let empty = AppState::default();
        let loaded = AppState::index_resources(DockerInventory::default());
        assert!(route_inventory_changed(
            Route::Overview,
            true,
            &empty,
            &loaded
        ));
        assert!(!route_inventory_changed(
            Route::Overview,
            true,
            &loaded,
            &loaded
        ));
    }

    #[test]
    fn unrelated_inventory_does_not_invalidate_the_current_route() {
        // Build state through the same store that keeps unchanged maps shared by views.
        let store = crate::store::Store::default();
        use marsa_client::api::{DaemonEvent, DaemonSnapshot, EngineStatus, daemon_event::Body};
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
        let before = store.select(Clone::clone).current().clone();
        store.replace_docker(
            DockerInventory {
                volumes: vec![VolumeSummary {
                    name: "fixture".into(),
                    driver: "local".into(),
                    scope: "local".into(),
                    created_at: None,
                }],
                ..Default::default()
            },
            store.docker_revision(),
        );
        let after = store.select(Clone::clone).current().clone();
        let redraw_count = |route, palette_open| {
            usize::from(route_inventory_changed(
                route,
                palette_open,
                &before,
                &after,
            ))
        };
        assert_eq!(redraw_count(Route::Images, false), 0);
        assert_eq!(redraw_count(Route::Containers, false), 0);
        assert_eq!(redraw_count(Route::Volumes, false), 1);
        assert_eq!(redraw_count(Route::Overview, false), 1);
        assert_eq!(redraw_count(Route::Images, true), 1);
    }
}
