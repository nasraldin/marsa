//! Mirrored workspace sidebar and live engine indicator.

use crate::screens::workspace::{self, PREVIEW, controls};
use marsa_ui::{
    ColorToken, brand_mark_for_source,
    direction::{LogicalStyle as _, POPOVER_BOTTOM_START},
    gpui::StatefulInteractiveElement as _,
    gpui::{
        Animation, AnimationExt, AnyElement, Context, Div, FontWeight, InteractiveElement,
        IntoElement, ParentElement, SpringAnimation, SpringConfig, Styled, StyledImage, Window,
        div, img, prelude::FluentBuilder, px, svg,
    },
    gpui_component::{
        Disableable as _, Icon, IconName, Selectable,
        button::{Button, ButtonVariants},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    is_brand_mark,
};
use marsa_ui::{gui_keys as gui, tokens::typography::ui_size};
use std::time::{Duration, Instant};

use crate::screens::{
    common::{align, color, row},
    external_inventory::ExternalWorkspace,
    system::{SystemView, environment_icon_path},
};

use marsa_ui::gpui_component::scroll::ScrollableElement as _;

use super::{Desktop, Environment, navigation::Route, status};
use workspace::layouts::{Navigation, layout};

// A critically damped spring preserves velocity on rapid reversals. The
// rail and toolbar spacer follow the same target, including under Reduce Motion.
fn width_transition(id: &'static str, node: Div, width: f32) -> AnyElement {
    node.flex_shrink_0()
        .with_spring(
            id,
            SpringAnimation::new(SpringConfig::new(1600., 80., 1.))
                .to(px(width))
                .with_epsilon(0.25),
            |node, w| node.w(w),
        )
        .into_any_element()
}

pub(super) fn render(
    desktop: &mut Desktop,
    window: &marsa_ui::gpui::Window,
    cx: &mut Context<Desktop>,
) -> (Option<Div>, Option<AnyElement>) {
    let locale = desktop.locale;
    let style = layout(desktop.options.design);
    let edge = PREVIEW && style.full_bleed;
    let horizontal_nav = PREVIEW && style.horizontal;
    // On shorter titlebars reserve room for native controls before hiding labels.
    let tight = horizontal_nav && window.viewport_size().width < px(1512.);
    let palette = desktop.palette;
    let constrained = desktop.navigation_constrained(window);
    let minimal = constrained || desktop.collapsed;
    let foreground_ink = color(palette, ColorToken::TextPrimary);
    let soft_hover = color(palette, ColorToken::WorkspaceRail);
    let quiet = marsa_ui::gpui_component::button::ButtonCustomVariant::new(cx)
        .foreground(foreground_ink)
        .hover(soft_hover)
        .active(soft_hover);
    let foreground = color(palette, ColorToken::TextMuted);
    let width = if minimal {
        if PREVIEW {
            82.
        } else {
            marsa_ui::direction::COLLAPSED_SIDEBAR_WIDTH
        }
    } else if PREVIEW {
        workspace::density(cx).rail()
    } else {
        216.
    };
    let collapse_label = if constrained {
        gui::GUI_WORKSPACE_LABELS_LIMIT.text(locale)
    } else if horizontal_nav && desktop.collapsed {
        gui::GUI_WORKSPACE_SHOW_LABELS.text(locale)
    } else if horizontal_nav {
        gui::GUI_WORKSPACE_HIDE_LABELS.text(locale)
    } else if desktop.collapsed {
        gui::GUI_DESKTOP_EXPAND_SIDEBAR.text(locale)
    } else {
        gui::GUI_DESKTOP_COLLAPSE_SIDEBAR.text(locale)
    };
    let toolbar = marsa_ui::gpui_component::button::ButtonCustomVariant::new(cx)
        .foreground(foreground_ink)
        .hover(color(palette, ColorToken::Workspace))
        .active(color(palette, ColorToken::AccentSubtle));
    let collapse = Button::new("sidebar-toggle")
        .ghost()
        .size(px(36.))
        .p_0()
        .when(!PREVIEW, |b| b.bg(color(palette, ColorToken::GlassControl)))
        .when(!PREVIEW, |b| {
            b.child(marsa_ui::direction::sidebar_toggle(desktop.collapsed))
        })
        .when(PREVIEW, |b| {
            let button = b.custom(toolbar).disabled(constrained).flex_shrink_0();
            if horizontal_nav {
                return button.size(px(controls::ACTION)).rounded_full().child(
                    svg()
                        .path(if minimal {
                            "icons/panel-top-open.svg"
                        } else {
                            "icons/panel-top-close.svg"
                        })
                        .size(px(22.))
                        .text_color(foreground),
                );
            }
            let angle = if minimal == (locale == marsa_ui::Locale::Arabic) {
                std::f32::consts::FRAC_PI_2
            } else {
                -std::f32::consts::FRAC_PI_2
            };
            let ink = foreground;
            let panel = row(locale)
                .w(px(24.))
                .h(px(19.))
                .overflow_hidden()
                .rounded(px(5.))
                .border(px(1.5))
                .border_color(ink)
                .child(
                    div()
                        .h_full()
                        .w(px(6.))
                        .bg(ink.opacity(0.24))
                        .border_end(px(1.), cx)
                        .border_color(ink),
                )
                .child(
                    Icon::new(IconName::ChevronDown)
                        .rotate(marsa_ui::gpui::radians(angle))
                        .size(px(14.))
                        .text_color(ink),
                );
            if minimal {
                button
                    .size(px(controls::ACTION))
                    .rounded_full()
                    .child(panel)
            } else {
                controls::action(button).w_full().px_2().child(
                    row(locale)
                        .w_full()
                        .gap_2()
                        .text_color(ink)
                        .child(panel.flex_shrink_0())
                        .child(collapse_label),
                )
            }
        })
        .accessibility_label(collapse_label)
        .tooltip(collapse_label)
        .on_click(cx.listener(|desktop, _, window, cx| {
            desktop.toggle_navigation(window, cx);
        }));
    let collapsed = minimal;
    let nav_icon = px(if !PREVIEW {
        36.
    } else if collapsed {
        44.
    } else {
        40.
    });
    let mut navigation = div()
        .id("sidebar-navigation")
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_3()
        .when(collapsed, |nav| nav.items_center());
    let mut horizontal = row(locale).w_full().gap_2().justify_between();
    for (title, routes) in [
        (
            gui::GUI_DESKTOP_WORKSPACE.text(locale),
            Route::WORKSPACE.as_slice(),
        ),
        (
            gui::GUI_DESKTOP_SYSTEM.text(locale),
            Route::SYSTEM.as_slice(),
        ),
    ] {
        let group = if horizontal_nav {
            row(locale).items_center().gap_1()
        } else {
            div()
                .flex()
                .flex_col()
                .when(collapsed, |group| group.items_center().gap_2())
                .when(!collapsed, |group| group.gap_1())
        };
        let group = group
            .children((!collapsed && !horizontal_nav).then(|| {
                align(
                    div()
                        .text_size(ui_size(if PREVIEW { 12. } else { 11. }))
                        .text_color(foreground)
                        .px_2(),
                    locale,
                )
                .child(title)
            }))
            .children(routes.iter().copied().map(|route| {
                let selected = route == desktop.route;
                let label = route.name(locale);
                let icon_color = if selected {
                    color(palette, ColorToken::AccentDefault)
                } else {
                    foreground
                };
                let label_color = if selected {
                    icon_color
                } else {
                    color(palette, ColorToken::TextPrimary)
                };
                let item = Button::new(("route", route as usize))
                    .ghost()
                    .selected(selected)
                    .toggled(selected)
                    .accessibility_label(label)
                    .tooltip(label)
                    .rounded(px(if PREVIEW { 15. } else { 10. }))
                    .when(PREVIEW, |b| b.custom(quiet))
                    .p_0();
                let item = if collapsed {
                    item.size(nav_icon)
                } else if horizontal_nav {
                    item.h(nav_icon).px(px(if tight { 3. } else { 8. }))
                } else {
                    item.w_full().h(nav_icon).px_2()
                };
                let item = if selected {
                    item.bg(color(palette, ColorToken::AccentSubtle))
                } else {
                    item
                };
                item.child(
                    row(locale)
                        .when(collapsed, |row| row.size(nav_icon).justify_center())
                        .when(!collapsed && !horizontal_nav, |row| row.w_full().gap_3())
                        .when(horizontal_nav, |r| r.gap(px(if tight { 4. } else { 8. })))
                        .items_center()
                        .text_size(ui_size(if PREVIEW { 14. } else { 13. }))
                        .when(PREVIEW && selected, |r| r.font_weight(FontWeight::SEMIBOLD))
                        .text_color(label_color)
                        .child(
                            svg()
                                .path(route.icon())
                                .size(px(if PREVIEW && collapsed { 22. } else { 18. }))
                                .text_color(icon_color),
                        )
                        .children((!collapsed).then_some(label)),
                )
                .on_click(cx.listener(move |desktop, _, _, cx| desktop.navigate(route, cx)))
            }));
        if horizontal_nav {
            horizontal = horizontal.child(group);
        } else {
            navigation = navigation.child(group);
        }
    }
    let picker = context_card(
        desktop,
        palette,
        collapsed || horizontal_nav,
        horizontal_nav,
        cx,
    );
    if PREVIEW {
        let brand = workspace_brand(desktop, collapsed, window, cx);
        let command = gui::GUI_DESKTOP_SEARCH_COMMANDS.text(locale);
        let search = controls::action(Button::new("workspace-commands").custom(quiet))
            .w(px(320.))
            .px_3()
            .bg(color(palette, ColorToken::Workspace))
            .accessibility_label(command)
            .tooltip(gui::GUI_DESKTOP_SEARCH_K.text(locale))
            .child(
                row(locale)
                    .w_full()
                    .gap_2()
                    .text_color(foreground)
                    .child(Icon::new(IconName::Search).size(px(18.)))
                    .child(align(div().flex_1().text_size(ui_size(14.)), locale).child(command))
                    .child(div().text_size(ui_size(13.)).child("⌘K")),
            )
            .on_click(cx.listener(|shell, _, window, cx| shell.open_palette(window, cx)));
        let action =
            |id: &'static str, icon: &'static str, label: &'static str, hint: &'static str| {
                controls::action(Button::new(id).custom(toolbar))
                    .px_3()
                    .accessibility_label(hint)
                    .tooltip(hint)
                    .child(
                        row(locale)
                            .gap_2()
                            .text_color(foreground_ink)
                            .child(Icon::default().path(icon).size(px(19.)))
                            .child(label),
                    )
            };
        let choose = action(
            "workspace-style",
            "icons/layers.svg",
            style.name.text(locale),
            gui::GUI_STYLE_TITLE.text(locale),
        )
        .w(ui_size(108.))
        .on_click(cx.listener(|desktop, _, window, cx| desktop.select_style(false, window, cx)));
        let appearance = gui::GUI_DESKTOP_SETTINGS_APPEARANCE.text(locale);
        let edit = action(
            "edit-appearance",
            "icons/palette.svg",
            appearance,
            appearance,
        )
        .w(ui_size(136.))
        .when(desktop.editor.is_some(), |b| {
            b.bg(color(palette, ColorToken::Workspace))
        })
        .on_click(cx.listener(|desktop, _, window, cx| desktop.edit_appearance(window, cx)));
        // Search follows the sheet, inset 8 px from its leading edge. Native
        // window controls share the navigation area, never the search field.
        let rtl = locale == marsa_ui::Locale::Arabic;
        let spacer = if horizontal_nav {
            0.
        } else if edge {
            width - 8.
        } else {
            width
        };
        let actions = row(locale)
            .w_full()
            .flex_shrink_0()
            .h(px(56.))
            .gap_2()
            .padding_end(px(if rtl && !horizontal_nav { 86. } else { 16. }), cx)
            .child(width_transition("page-start", div(), spacer))
            .child(search)
            .child(div().flex_1())
            .child(choose)
            .child(edit);
        let top = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .when(edge, |el| el.pt_2().px_2());
        if horizontal_nav {
            // Tide has no rail. Reserve native titlebar space on the routes
            // row and keep the same command row immediately above its page.
            let destinations = row(locale)
                .w_full()
                .h(px(50.))
                .padding_start(px(if rtl { 8. } else { 86. }), cx)
                .padding_end(px(if rtl { 86. } else { 8. }), cx)
                .gap_2()
                .child(width_transition(
                    "brand-width",
                    row(locale).overflow_hidden().child(brand),
                    if collapsed { 44. } else { LOGO_WIDTH },
                ))
                .child(
                    div()
                        .id("all-destinations")
                        .flex_1()
                        .min_w_0()
                        .overflow_x_scroll()
                        .child(controls::reveal(
                            horizontal,
                            ("tide-labels", usize::from(collapsed)),
                        )),
                )
                .child(div().flex_shrink_0().w(px(controls::ACTION)).child(picker))
                .child(collapse);
            return (Some(top.child(destinations).child(actions)), None);
        }
        let top = top.child(actions);
        let top = top
            .when(!edge && style.navigation == Navigation::Header, |el| {
                el.pb_4()
            })
            .when(style.navigation == Navigation::Integrated, |el| {
                el.pb(px(2.))
            });
        let rail = div()
            .flex()
            .flex_col()
            .h_full()
            .flex_shrink_0()
            .w(px(width))
            .px_4()
            .when(collapsed, |r| r.px_2())
            .pt_3()
            .pb_4()
            .gap_4()
            .child(
                row(locale)
                    .flex_shrink_0()
                    .h(px(52.))
                    .when(collapsed, |r| r.justify_center())
                    .child(brand),
            )
            .child(navigation.overflow_y_scrollbar())
            // Keep both controls outside the scrolling list. The same point
            // on the toggle works before and after a change in rail width.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap_1()
                    .when(collapsed, |footer| footer.items_center())
                    .child(
                        div()
                            .w(px(if collapsed {
                                controls::ACTION
                            } else {
                                width - 32.
                            }))
                            .child(picker),
                    )
                    .child(collapse),
            );
        let rail = row(locale).h_full().overflow_hidden().child(rail);
        return (Some(top), Some(width_transition("rail-width", rail, width)));
    }
    // Leave the shipping shell unchanged while the design preview is opt-in.
    let brand = row(locale)
        .gap_2()
        .child(img(marsa_ui::MARSA_MARK).size(px(30.)))
        .children((!desktop.collapsed).then(|| {
            div()
                .text_size(ui_size(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(gui::GUI_DESKTOP_MARSA.text(locale))
        }));
    (
        None,
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .w(px(width))
                .flex_shrink_0()
                .h_full()
                .p_2()
                .rounded(px(14.))
                .border_1()
                .border_color(color(palette, ColorToken::BorderSubtle))
                .bg(color(palette, ColorToken::BgSidebar))
                .child(if collapsed {
                    // Clear the traffic lights (y≈18, ~14px tall) before the toggle and brand.
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w_full()
                        .pt(px(40.))
                        .gap_3()
                        .pb_2()
                        .child(collapse)
                        .child(brand)
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .pt(px(4.))
                        .child(row(locale).h(px(36.)).justify_row_end().child(collapse))
                        .child(row(locale).px_2().pb_3().child(brand))
                })
                // Collapsed rail still scrolls if needed; square icon buttons keep equal side padding.
                .child(navigation.overflow_y_scrollbar())
                .child(picker)
                .into_any_element(),
        ),
    )
}

fn context_card(
    desktop: &Desktop,
    palette: marsa_ui::Palette,
    short: bool,
    horizontal: bool,
    cx: &mut Context<Desktop>,
) -> impl IntoElement + use<> {
    let locale = desktop.locale;
    let engine = desktop.context_engine(cx);
    let current = desktop.environment.read(cx).clone();
    let workspace = desktop
        .external_inventory
        .iter()
        .find(|workspace| current.includes_external(workspace));
    let context = if current.includes_marsa() || workspace.is_some() {
        let (name, _) = desktop
            .system
            .read(cx)
            .environment_presentation(workspace.map(AsRef::as_ref));
        if PREVIEW && current.includes_marsa() && name == "Marsa" {
            gui::GUI_DESKTOP_MARSA.text(locale).into()
        } else {
            crate::screens::common::technical(&name)
        }
    } else {
        current.display()
    };
    let label = gui::GUI_DESKTOP_DOCKER_CONTEXT.text(locale);
    let state_text = desktop.context_status_text(engine, cx);
    let description = format!("{label}: {context} · {state_text}");
    let system = desktop.system.read(cx);
    let active_icon = if current.includes_marsa() {
        marsa_ui::MARSA_MARK
    } else {
        workspace.map_or("icons/server.svg", |workspace| {
            context_icon(system, workspace)
        })
    };
    let mut local_name = system.environment_presentation(None).0;
    if PREVIEW && local_name == "Marsa" {
        local_name = gui::GUI_DESKTOP_MARSA.text(locale).into();
    }
    let choices = std::iter::once((Environment::Marsa, local_name, marsa_ui::MARSA_MARK))
        .chain(desktop.external_inventory.iter().map(|workspace| {
            (
                Environment::from(workspace.as_ref()),
                system.environment_presentation(Some(workspace)).0,
                context_icon(system, workspace),
            )
        }))
        .collect::<Vec<_>>();
    let desktop_entity = cx.entity().downgrade();
    let button = Button::new("sidebar-engine-state")
        .ghost()
        .w_full()
        .rounded(px(10.))
        .border_1()
        .border_color(color(palette, ColorToken::GlassEdge))
        .bg(color(palette, ColorToken::BgElevated))
        .when(PREVIEW, |b| {
            b.border_0().bg(marsa_ui::gpui::transparent_black()).custom(
                marsa_ui::gpui_component::button::ButtonCustomVariant::new(cx)
                    .hover(color(palette, ColorToken::WorkspaceRail)),
            )
        })
        .accessibility_label(description.clone())
        .tooltip(description);
    let (status_text, status_surface) = status::themes(engine);
    let button = if PREVIEW {
        let ink = color(palette, ColorToken::TextPrimary);
        let builtin = current.includes_marsa();
        let icon = if builtin {
            status::engine_symbol(engine).unwrap_or("icons/arrow-down-up.svg")
        } else {
            active_icon
        };
        let title = if builtin && context == gui::GUI_DESKTOP_MARSA.text(locale) {
            gui::GUI_SETTINGS_ENVIRONMENTS.text(locale).into()
        } else {
            context.clone()
        };
        let item = row(locale)
            .w_full()
            .gap_2()
            .text_color(ink)
            .when(short, |r| r.justify_center())
            .child(
                row(locale)
                    .w(px(24.))
                    .flex_shrink_0()
                    .justify_center()
                    .child(engine_mark(icon, 19., Some(ink))),
            )
            .when(!short, |r| {
                r.child(align(div().min_w_0().flex_1().truncate(), locale).child(title))
                    .child(
                        svg()
                            .path("icons/chevrons-up-down.svg")
                            .size(px(15.))
                            .text_color(color(palette, ColorToken::TextMuted)),
                    )
            });
        controls::action(button)
            .px_2()
            .when(short, |b| b.p_0().rounded_full())
            .child(item)
    } else {
        let engine_icon = div()
            .size(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .bg(color(palette, status_surface))
            .child(engine_mark(
                active_icon,
                26.,
                Some(color(palette, status_text)),
            ));
        if short {
            button.h(px(52.)).p_0().child(engine_icon)
        } else {
            button.h(px(58.)).px_2().child(
                row(locale)
                    .w_full()
                    .gap_2()
                    .child(engine_icon)
                    .child(
                        align(div().min_w_0().flex_1().flex().flex_col().gap_1(), locale)
                            .child(
                                div()
                                    .truncate()
                                    .text_size(ui_size(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(color(palette, ColorToken::TextPrimary))
                                    .child(context),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(ui_size(12.))
                                    .text_color(color(palette, status_text))
                                    .child(state_text),
                            ),
                    )
                    .child(
                        Icon::new(IconName::ChevronUp)
                            .size(px(14.))
                            .text_color(color(palette, ColorToken::TextMuted)),
                    ),
            )
        }
    };
    button.dropdown_menu_with_anchor(
        if horizontal {
            marsa_ui::direction::POPOVER_TOP_START
        } else {
            POPOVER_BOTTOM_START
        },
        move |menu, _, _| {
            let menu = choices.iter().fold(menu, |menu, (choice, name, icon)| {
                let picked = choice.clone();
                let desktop = desktop_entity.clone();
                let label = crate::screens::common::technical(name);
                let path = *icon;
                // Brand marks keep authored colors; monochrome glyphs use Icon tinting.
                let item = if is_brand_mark(path) {
                    PopupMenuItem::element(move |_, _| {
                        row(locale)
                            .gap_2()
                            .items_center()
                            .child(img(path).size(px(16.)).flex_shrink_0())
                            .child(label.clone())
                    })
                } else {
                    PopupMenuItem::new(label).icon(Icon::default().path(path))
                };
                menu.item(
                    item.checked(choice.same_identity(&current))
                        .on_click(move |_, _, cx| {
                            let _ = desktop.update(cx, |desktop, cx| {
                                desktop.select_environment(picked.clone(), cx)
                            });
                        }),
                )
            });
            let desktop = desktop_entity.clone();
            menu.separator().item(
                PopupMenuItem::new(gui::GUI_ENVIRONMENT_MANAGE.text(locale)).on_click(
                    move |_, _, cx| {
                        let _ = desktop.update(cx, |desktop, cx| desktop.open_contexts(cx));
                    },
                ),
            )
        },
    )
}

// A capped GPUI animation still schedules a window redraw. Only keep it
// alive during use. Input extends the glide without restarting its phase.
#[derive(Default)]
pub(super) struct Glide {
    last_activity: Option<Instant>,
}

impl Glide {
    const COAST: Duration = Duration::from_secs(10);

    pub(super) fn enabled(&self) -> bool {
        self.last_activity.is_some()
    }

    fn amplitude(&mut self, enabled: bool, now: Instant) -> f32 {
        if !enabled {
            self.last_activity = None;
            return 0.;
        }
        let elapsed = now.duration_since(*self.last_activity.get_or_insert(now));
        Self::COAST.saturating_sub(elapsed).as_secs_f32().min(1.)
    }

    pub(super) fn interact(&mut self, now: Instant) -> bool {
        let Some(last) = self.last_activity.as_mut() else {
            return false;
        };
        let settled = now.duration_since(*last) >= Self::COAST;
        *last = now;
        settled
    }
}

// Both supplied lockups are 848 × 210. The Manta occupies the first 326
// units in reading order. Two clipped views of the original SVG keep the
// lettering completely still, including when the engine is stopped.
const LOGO_WIDTH: f32 = 136.;

fn swim_offset(progress: f32) -> (f32, f32) {
    let phase = progress * std::f32::consts::TAU;
    // A small glide follows the downstroke. The return is slower.
    (
        1.2 * phase.cos(),
        -3.5 * phase.sin() - 0.7 * (2. * phase).sin(),
    )
}

fn workspace_brand(
    desktop: &mut Desktop,
    short: bool,
    window: &Window,
    cx: &Context<Desktop>,
) -> impl IntoElement + use<> {
    let locale = desktop.locale;
    let (image, width, height, mark) = if short {
        (marsa_ui::MARSA_MARK, 44., 44., 44.)
    } else {
        (
            marsa_ui::workspace_logo(locale, desktop.palette.is_dark()),
            LOGO_WIDTH,
            LOGO_WIDTH * 210. / 848.,
            LOGO_WIDTH * 326. / 848.,
        )
    };
    let active = status::engine_symbol(desktop.engine()).is_none();
    let swim = active
        && !cx.reduce_motion()
        && window.is_window_active()
        && window.is_visible()
        && desktop.editor.is_none()
        && !desktop.palette_open;
    let amplitude = desktop.glide.amplitude(swim, Instant::now());
    let artwork = || img(image).w(px(width)).h(px(height)).flex_shrink_0();
    let ray = row(locale)
        .absolute()
        .inset_start(px(0.), cx)
        .top_0()
        .w(px(width))
        .h_full()
        .justify_center()
        .child(artwork().grayscale(!active));
    let frame = row(locale)
        .w(px(width))
        .h(px(44.))
        .flex_shrink_0()
        .child(
            div()
                .relative()
                .w(px(mark))
                .h_full()
                .overflow_hidden()
                .child(if amplitude > 0. {
                    ray.with_animation(
                        "manta-swim",
                        Animation::new(Duration::from_millis(3400))
                            .repeat()
                            .with_max_fps(12.),
                        move |ray, progress| {
                            let (dx, dy) = swim_offset(progress);
                            // Center the rigid artwork in the moving crop. Its
                            // dimensions never change and the wordmark stays fixed.
                            ray.w(px(width + 2. * amplitude * dx))
                                .top(px(amplitude * dy))
                        },
                    )
                    .into_any_element()
                } else {
                    ray.into_any_element()
                }),
        )
        .when(!short, |r| {
            r.child(
                div()
                    .relative()
                    .w(px(width - mark))
                    .h_full()
                    .overflow_hidden()
                    .child(
                        row(locale)
                            .absolute()
                            .inset_start(px(-mark), cx)
                            .top_0()
                            .w(px(width))
                            .h_full()
                            .child(artwork()),
                    ),
            )
        });
    frame
        .id("workspace-brand")
        .role(marsa_ui::gpui::accesskit::Role::Image)
        .aria_label(gui::GUI_DESKTOP_MARSA.text(locale))
        .aria_description(status::text(locale, desktop.engine()))
}

/// Render a context glyph. Brand SVGs/PNGs use `img` so theme tinting cannot recolor them.
fn engine_mark(path: &'static str, size: f32, tint: Option<marsa_ui::gpui::Hsla>) -> AnyElement {
    if is_brand_mark(path) {
        img(path).size(px(size)).flex_shrink_0().into_any_element()
    } else {
        let mut glyph = svg().path(path).size(px(size));
        if let Some(tint) = tint {
            glyph = glyph.text_color(tint);
        }
        glyph.into_any_element()
    }
}

fn context_icon(system: &SystemView, workspace: &ExternalWorkspace) -> &'static str {
    let (name, icon) = system.environment_presentation(Some(workspace));
    if let Some(mark) =
        brand_mark_for_source(&name).or_else(|| brand_mark_for_source(&workspace.source))
    {
        return mark;
    }
    let lima_like =
        workspace.endpoint.lima_instance().is_some() || workspace.source.starts_with("Colima · ");
    if lima_like && workspace.endpoint.managed_id().is_none() {
        return "icons/laptop.svg";
    }
    environment_icon_path(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glide_coasts_to_rest_and_only_resumes_when_enabled() {
        let mut glide = Glide::default();
        let start = Instant::now();
        let end = start + Glide::COAST;
        assert_eq!(glide.amplitude(true, start), 1.);
        assert_eq!(glide.amplitude(true, end - Duration::from_millis(500)), 0.5);
        assert_eq!(glide.amplitude(true, end), 0.);
        assert!(glide.interact(end));
        assert_eq!(glide.amplitude(true, end), 1.);
        assert!(!glide.interact(end + Duration::from_secs(1)));
        assert_eq!(glide.amplitude(false, end + Glide::COAST), 0.);
        assert!(!glide.interact(end + Glide::COAST));
        assert!(!glide.enabled());
    }

    #[test]
    fn manta_stays_in_its_clip_through_a_seamless_cycle() {
        for step in 0..=100 {
            let (x, y) = swim_offset(step as f32 / 100.);
            assert!(x.abs() <= 1.2 && y.abs() < 4.);
        }
        let (x, y) = swim_offset(1.);
        assert!((x - swim_offset(0.).0).abs() < 0.001 && y.abs() < 0.001);
        assert!(swim_offset(0.25).1 < -3. && swim_offset(0.75).1 > 3.);
    }
}
