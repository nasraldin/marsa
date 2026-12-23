//! Mirrored workspace sidebar and live engine indicator.

use crate::screens::workspace::{self, PREVIEW};
use marsa_ui::{
    ColorToken, brand_mark_for_source,
    direction::{LogicalStyle as _, POPOVER_BOTTOM_START},
    gpui::StatefulInteractiveElement as _,
    gpui::{
        AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
        Styled, div, img, prelude::FluentBuilder, px, svg,
    },
    gpui_component::{
        Icon, IconName, Selectable,
        button::{Button, ButtonVariants},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    is_brand_mark,
};
use marsa_ui::{gui_keys as gui, tokens::typography::ui_size};

use crate::screens::{
    common::{align, color, row},
    external_inventory::ExternalWorkspace,
    system::{SystemView, environment_icon_path},
};

use marsa_ui::gpui_component::scroll::ScrollableElement as _;

use super::{Desktop, Environment, navigation::Route, status};
use workspace::layouts::{Navigation, layout};

pub(super) fn render(
    desktop: &Desktop,
    window: &marsa_ui::gpui::Window,
    cx: &mut Context<Desktop>,
) -> (Option<Div>, Option<Div>) {
    let locale = desktop.locale;
    let style = layout(desktop.options.design);
    let in_rail = PREVIEW && style.navigation == Navigation::Sidebar;
    let integrated = PREVIEW && style.navigation == Navigation::Integrated;
    let horizontal_nav = PREVIEW && style.horizontal;
    let palette = desktop.palette;
    let constrained = PREVIEW
        && style.icons_only(
            f32::from(window.viewport_size().width),
            desktop.display.ui_font_size != marsa_ui::preferences::UiFontSize::Default,
            Route::WORKSPACE.len() + Route::SYSTEM.len(),
        );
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
    let collapse_label = if desktop.collapsed {
        gui::GUI_DESKTOP_EXPAND_SIDEBAR.text(locale)
    } else {
        gui::GUI_DESKTOP_COLLAPSE_SIDEBAR.text(locale)
    };
    let collapse = Button::new("sidebar-toggle")
        .ghost()
        .size(px(36.))
        .p_0()
        .when(!PREVIEW, |b| b.bg(color(palette, ColorToken::GlassControl)))
        .when(PREVIEW, |b| b.custom(quiet))
        .accessibility_label(collapse_label)
        .tooltip(collapse_label)
        .child(marsa_ui::direction::sidebar_toggle(desktop.collapsed))
        .on_click(cx.listener(|desktop, _, _, cx| {
            desktop.toggle_navigation(cx);
        }));
    let brand = row(locale)
        .gap_2()
        .child(img(marsa_ui::MARSA_MARK).size(px(30.)))
        .children((!desktop.collapsed).then(|| {
            div()
                .text_size(ui_size(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(gui::GUI_DESKTOP_MARSA.text(locale))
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
    let mut horizontal = row(locale).w_full().px_4().pb_2().gap_2().justify_between();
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
                    item.h(nav_icon).px_3()
                } else {
                    item.w_full().h(nav_icon).px_2()
                };
                let item = if selected {
                    item.bg(color(
                        palette,
                        if PREVIEW && !in_rail {
                            ColorToken::Workspace
                        } else {
                            ColorToken::AccentSubtle
                        },
                    ))
                } else {
                    item
                };
                item.child(
                    row(locale)
                        .when(collapsed, |row| row.size(nav_icon).justify_center())
                        .when(!collapsed && !horizontal_nav, |row| row.w_full().gap_3())
                        .when(horizontal_nav, |r| r.gap_2())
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
    let footer =
        context_card(desktop, palette, (in_rail || !PREVIEW) && collapsed, cx).into_any_element();
    if PREVIEW {
        let short = in_rail && collapsed;
        let command = gui::GUI_DESKTOP_SEARCH_COMMANDS.text(locale);
        let search = Button::new("workspace-commands")
            .custom(quiet)
            .h(px(40.))
            .px_3()
            .rounded(px(20.))
            .when(in_rail, |b| b.w_full().bg(soft_hover))
            .when(!in_rail, |b| {
                b.w(px(320.)).bg(color(palette, ColorToken::Workspace))
            })
            .accessibility_label(command)
            .tooltip(gui::GUI_DESKTOP_SEARCH_K.text(locale))
            .child(
                row(locale)
                    .w_full()
                    .items_center()
                    .gap_2()
                    .when(short, |r| r.justify_center())
                    .text_color(foreground)
                    .child(Icon::new(IconName::Search).size(px(18.)))
                    .when(!short, |r| {
                        r.child(align(div().flex_1().text_size(ui_size(14.)), locale).child(
                            if in_rail {
                                gui::GUI_WORKSPACE_COMMANDS.text(locale)
                            } else {
                                command
                            },
                        ))
                        .child(div().text_size(ui_size(13.)).child("⌘K"))
                    }),
            )
            .on_click(cx.listener(|shell, _, window, cx| shell.open_palette(window, cx)));
        let appearance = gui::GUI_DESKTOP_SETTINGS_APPEARANCE.text(locale);
        let edit = Button::new("edit-appearance")
            .custom(quiet)
            .h(px(40.))
            .px_2()
            .accessibility_label(appearance)
            .tooltip(appearance)
            .child(
                row(locale)
                    .items_center()
                    .gap_2()
                    .text_color(foreground_ink)
                    .child(Icon::default().path("icons/palette.svg").size(px(20.)))
                    .children((!short).then_some(appearance)),
            )
            .on_click(cx.listener(|desktop, _, window, cx| desktop.edit_appearance(window, cx)));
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
            .gap_4();
        if in_rail {
            let chrome = row(locale)
                .w_full()
                .justify_row_end()
                .when(short, |r| r.pt_8())
                .children((!constrained).then_some(collapse));
            return (
                None,
                Some(
                    rail.child(chrome)
                        .child(footer)
                        .child(search)
                        .child(navigation.overflow_y_scrollbar())
                        .child(edit),
                ),
            );
        }
        if integrated {
            // Keep environment identity in the fixed header, even in icon mode.
            let style_name = style.name.text(locale);
            let choose = Button::new("workspace-style")
                .custom(quiet)
                .h(px(40.))
                .px_3()
                .rounded(px(14.))
                .accessibility_label(gui::GUI_STYLE_TITLE.text(locale))
                .tooltip(gui::GUI_STYLE_TITLE.text(locale))
                .child(
                    row(locale)
                        .items_center()
                        .gap_2()
                        .child(Icon::default().path("icons/layers.svg").size(px(18.)))
                        .children((!constrained).then_some(style_name)),
                )
                .on_click(
                    cx.listener(|desktop, _, window, cx| desktop.select_style(false, window, cx)),
                );
            let header = row(locale)
                .w_full()
                .flex_shrink_0()
                .items_center()
                .h(px(58.))
                .gap_3()
                .padding_start(
                    px(if locale == marsa_ui::Locale::Arabic {
                        16.
                    } else {
                        86.
                    }),
                    cx,
                )
                .padding_end(
                    px(if locale == marsa_ui::Locale::Arabic {
                        86.
                    } else {
                        16.
                    }),
                    cx,
                )
                .child(div().w(px(204.)).child(footer))
                .child(search)
                .child(div().flex_1())
                .child(choose)
                .child(edit);
            let nav =
                rail.child(navigation.overflow_y_scrollbar()).children(
                    (!constrained).then_some(
                        row(locale).items_center().gap_2().child(collapse).children(
                            (!collapsed).then(|| {
                                div()
                                    .text_size(ui_size(13.))
                                    .text_color(foreground)
                                    .child(collapse_label)
                            }),
                        ),
                    ),
                );
            return (Some(header), Some(nav));
        }
        let top = row(locale)
            .w_full()
            .h(px(if horizontal_nav { 58. } else { 72. }))
            .padding_start(
                px(if locale == marsa_ui::Locale::Arabic {
                    18.
                } else {
                    86.
                }),
                cx,
            )
            .padding_end(
                px(if locale == marsa_ui::Locale::Arabic {
                    86.
                } else {
                    18.
                }),
                cx,
            )
            .gap_4()
            .child(div().w(px(214.)).child(footer))
            .child(search)
            .child(div().flex_1())
            .child(edit)
            .children((!constrained).then_some(collapse));
        let top = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(top)
            .children(horizontal_nav.then(|| {
                div()
                    .id("all-destinations")
                    .w_full()
                    .overflow_x_scroll()
                    .child(horizontal)
            }));
        return (
            Some(top),
            (!horizontal_nav).then(|| rail.child(navigation.overflow_y_scrollbar())),
        );
    }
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
                .child(footer),
        ),
    )
}

fn context_card(
    desktop: &Desktop,
    palette: marsa_ui::Palette,
    short: bool,
    cx: &mut Context<Desktop>,
) -> impl marsa_ui::gpui::IntoElement {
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
    let state_text = if PREVIEW
        && current.includes_marsa()
        && matches!(
            engine,
            Some(marsa_client::api::EngineState::Ready | marsa_client::api::EngineState::Idle)
        )
        && locale == marsa_ui::Locale::Arabic
    {
        gui::GUI_DESKTOP_RUNNING.text(locale)
    } else {
        desktop.context_status_text(engine, cx)
    };
    let description = format!("{label}: {context} · {state_text}");
    let system = desktop.system.read(cx);
    let active_icon = if current.includes_marsa() {
        marsa_ui::MARSA_MARK
    } else {
        workspace.map_or("icons/server.svg", |workspace| {
            context_icon(system, workspace)
        })
    };
    let choices = std::iter::once((
        Environment::Marsa,
        system.environment_presentation(None).0,
        marsa_ui::MARSA_MARK,
    ))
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
    let engine_icon = div()
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.))
        .when(!PREVIEW, |b| b.bg(color(palette, status_surface)))
        .child(engine_mark(
            active_icon,
            if PREVIEW { 44. } else { 26. },
            Some(color(palette, status_text)),
        ));
    let button = if short {
        button
            .h(px(52.))
            .p_0()
            .child(engine_icon)
            .when(PREVIEW, |button| {
                button.child(
                    div()
                        .size(px(7.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(color(palette, status_text)),
                )
            })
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
                                .text_size(ui_size(if PREVIEW { 20. } else { 13. }))
                                .font_weight(if PREVIEW {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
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
                    Icon::new(if PREVIEW {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronUp
                    })
                    .size(px(14.))
                    .text_color(color(palette, ColorToken::TextMuted)),
                ),
        )
    };
    button.dropdown_menu_with_anchor(
        if PREVIEW {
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
