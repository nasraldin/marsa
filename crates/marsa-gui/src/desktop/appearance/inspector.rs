//! Keep the workspace preview and commit controls in place while editing one
//! set of preferences. Both sections use the same live, cancelable draft.
use super::*;
use marsa_ui::{
    TextKey,
    gpui::svg,
    gpui_component::{
        Icon,
        menu::{DropdownMenu as _, PopupMenuItem},
        switch::Switch,
    },
};
use selector::selection_mark;

const PANEL_WIDTH: f32 = 360.;
const PANEL_INSET: f32 = 16.;

fn label(l: Locale, text: &'static str) -> Div {
    align(
        div()
            .text_size(ui_size(14.))
            .font_weight(FontWeight::SEMIBOLD),
        l,
    )
    .child(text)
}

fn note(l: Locale, p: Palette, key: TextKey) -> Div {
    align(
        div()
            .text_size(ui_size(12.))
            .line_height(ui_size(18.))
            .text_color(color(p, ColorToken::TextMuted)),
        l,
    )
    .child(key.text(l))
}

fn group() -> Div {
    div().w_full().flex().flex_col().flex_shrink_0().gap_2()
}

fn section(p: Palette) -> Div {
    group()
        .pt_3()
        .border_t_1()
        .border_color(color(p, ColorToken::WorkspaceRule))
}

impl Desktop {
    fn style_dropdown(
        &self,
        edit: &Editor,
        o: Options,
        disabled: bool,
        viewport: preview::Viewport,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let (l, p) = (self.locale, self.palette);
        let selected = layout(o.design);
        let trigger = Button::new("choose-workspace")
            .ghost()
            .w_full()
            .h(px(78.))
            .px_3()
            .rounded(px(controls::CORNER))
            .bg(color(p, ColorToken::WorkspaceRail))
            .track_focus(&edit.style_entry)
            .tooltip(gui::GUI_STYLE_CHANGE.text(l))
            .disabled(disabled)
            .accessibility_label(format!(
                "{}. {}",
                gui::GUI_STYLE_CHANGE.text(l),
                selected.name.text(l)
            ))
            .child(
                row(l)
                    .w_full()
                    .gap_3()
                    .child(viewport.thumbnail(o, l, p))
                    .child(
                        align(group().flex_1().min_w_0().gap_0(), l)
                            .child(label(l, selected.name.text(l)).text_size(ui_size(17.)))
                            .child(note(l, p, gui::GUI_STYLE_TITLE)),
                    )
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(18.))
                            .text_color(color(p, ColorToken::AccentDefault)),
                    ),
            );
        // Popover handles pointer input outside its button, including when disabled.
        if disabled {
            return trigger.into_any_element();
        }
        let desktop = cx.entity().downgrade();
        marsa_ui::components::menu_trigger(trigger, &edit.style_entry)
            .dropdown_menu(move |menu, window, _| {
                // Keep the last row clear of Apply in a 600 px Tide window.
                let padding = if window.viewport_size().height < px(640.) {
                    px(2.)
                } else {
                    px(4.)
                };
                let menu = menu
                    .accessibility_label(gui::GUI_STYLE_TITLE.text(l))
                    .min_w(px(PANEL_WIDTH - 2. * PANEL_INSET - 2.));
                workspace::layouts::ALL
                    .iter()
                    .enumerate()
                    .fold(menu, |menu, (index, style)| {
                        let desktop = desktop.clone();
                        let name = style.name.text(l);
                        let current = o.design == style.id;
                        let mut preview = o;
                        preview.select(style.id);
                        menu.item(
                            PopupMenuItem::element(move |_, _| {
                                row(l)
                                    .flex_1()
                                    .gap_3()
                                    .py(padding)
                                    .child(viewport.thumbnail(preview, l, p))
                                    .child(label(l, name).flex_1().when(current, |el| {
                                        el.text_color(color(p, ColorToken::AccentDefault))
                                    }))
                                    .children(current.then(|| selection_mark(p)))
                            })
                            .accessibility_label(if current {
                                format!("{name}. {}", gui::GUI_STYLE_SELECTED.text(l))
                            } else {
                                name.to_owned()
                            })
                            .on_click(move |_, window, cx| {
                                let _ = desktop.update(cx, |this, cx| {
                                    this.choose_style(index, window, cx);
                                });
                            }),
                        )
                    })
            })
            .into_any_element()
    }

    fn reset_heading(
        &self,
        key: TextKey,
        action: TextKey,
        next: Options,
        cx: &Context<Self>,
    ) -> Div {
        row(self.locale)
            .w_full()
            .justify_between()
            .child(label(self.locale, key.text(self.locale)))
            .child(
                self.option_control(action, None, next, cx)
                    .size(px(26.))
                    .rounded_full()
                    .p_0()
                    .tooltip(action.text(self.locale))
                    .child(
                        svg()
                            .path("icons/rotate-ccw.svg")
                            .size(px(15.))
                            .text_color(color(self.palette, ColorToken::TextMuted)),
                    ),
            )
    }

    fn inspector_colors(&self, edit: &Editor, o: Options, cx: &Context<Self>) -> Div {
        let (l, p) = (self.locale, self.palette);
        let accent = color(p, ColorToken::AccentDefault);
        let fields = row(l).gap_3().children(
            [gui::GUI_ACCENT_TITLE, gui::GUI_WORKSPACE_BACKGROUND]
                .into_iter()
                .enumerate()
                .map(|(i, key)| {
                    group()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(note(l, p, key))
                        .child(
                            controls::field(resource_input(&edit.inputs[i]), p)
                                .disabled(edit.saving)
                                .aria_label(key.text(l))
                                .cleanable(true),
                        )
                }),
        );
        let background_modes = [
            (gui::GUI_WORKSPACE_GRADIENT, BackgroundStyle::Gradient),
            (gui::GUI_WORKSPACE_TINT, BackgroundStyle::Tint),
            (gui::GUI_WORKSPACE_SOLID, BackgroundStyle::Solid),
        ]
        .map(|(key, style)| {
            let mut next = o;
            next.style = style;
            (key, o.style == style, next)
        });
        let mut reset = o;
        reset.reset_appearance();
        group()
            .gap_3()
            .child(
                group()
                    .child(self.reset_heading(
                        gui::GUI_WORKSPACE_THEME,
                        gui::GUI_STYLE_RESET_COLORS,
                        reset,
                        cx,
                    ))
                    .child(self.theme_choices(o, cx)),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_WORKSPACE_PRESETS.text(l)))
                    .child(self.preset_choices(o, cx)),
            )
            .child(
                group()
                    .child(label(l, gui::GUI_WORKSPACE_CUSTOM_COLORS.text(l)))
                    .child(fields)
                    .child(if edit.invalid(cx) {
                        note(l, p, gui::GUI_WORKSPACE_INVALID)
                            .text_color(color(p, ColorToken::StatusError))
                    } else {
                        note(l, p, gui::GUI_WORKSPACE_ADJUSTED)
                    }),
            )
            .child(
                section(p)
                    .child(
                        row(l)
                            .justify_between()
                            .child(label(l, gui::GUI_WORKSPACE_BACKGROUND_STYLE.text(l)))
                            .child(
                                div()
                                    .w(px(76.))
                                    .h(px(16.))
                                    .rounded_full()
                                    .bg(background(p, o))
                                    .border_1()
                                    .border_color(color(p, ColorToken::BorderSubtle)),
                            ),
                    )
                    .child(self.segments(background_modes, cx))
                    .when(o.style == BackgroundStyle::Gradient, |el| {
                        let mut reverse = o;
                        reverse.reverse_gradient = !o.reverse_gradient;
                        let mut soft = o;
                        soft.soft_gradient = !o.soft_gradient;
                        let toggle = |key: TextKey, on, next, icon| {
                            self.option_control(key, Some(on), next, cx)
                                .flex_1()
                                .min_w_0()
                                .h(px(controls::FIELD))
                                .px_1()
                                .rounded(px(12.))
                                .border_1()
                                .border_color(color(p, ColorToken::BorderSubtle))
                                .when(on, |b| {
                                    b.bg(color(p, ColorToken::AccentSubtle))
                                        .border_color(accent)
                                })
                                .child(
                                    row(l)
                                        .gap_2()
                                        .text_size(ui_size(13.))
                                        .child(
                                            svg()
                                                .path(if on { "icons/check.svg" } else { icon })
                                                .size(px(15.))
                                                .text_color(if on {
                                                    accent
                                                } else {
                                                    color(p, ColorToken::TextMuted)
                                                }),
                                        )
                                        .child(key.text(l)),
                                )
                        };
                        let button = toggle(
                            gui::GUI_WORKSPACE_REVERSE,
                            o.reverse_gradient,
                            reverse,
                            "icons/arrow-down-up.svg",
                        );
                        #[cfg(feature = "qualification")]
                        let button = button.track_focus(&edit.reverse_focus);
                        el.child(row(l).gap_2().child(button).child(toggle(
                            gui::GUI_WORKSPACE_SOFTEN,
                            o.soft_gradient,
                            soft,
                            "icons/feather.svg",
                        )))
                    }),
            )
    }

    fn inspector_layout(&self, o: Options, cx: &Context<Self>) -> Div {
        let (l, p) = (self.locale, self.palette);
        let style = layout(o.design);
        let switch = |id, key: TextKey, on, next| {
            row(l)
                .justify_between()
                .min_h(px(32.))
                .gap_2()
                .child(align(div().text_size(ui_size(14.)).flex_1(), l).child(key.text(l)))
                .child(
                    Switch::new(id)
                        .checked(on)
                        .accessibility_label(key.text(l))
                        .disabled(self.editor_saving())
                        .color(color(p, ColorToken::AccentDefault))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.apply_options(next, window, cx)
                        })),
                )
        };
        let mut rail = o;
        rail.set_collapsed(!o.collapsed);
        let mut summary = o;
        summary.set_summary(!o.summary());
        let mut defaults = o;
        defaults.reset_workspace();
        let mut view = o;
        view.reset_resource();
        let mut ports = o;
        ports.show_ports = !o.show_ports;
        let mut age = o;
        age.show_age = !o.show_age;
        let mut id = o;
        id.show_id = !o.show_id;
        group()
            .gap_3()
            .child(
                row(l)
                    .justify_between()
                    .child(label(l, gui::GUI_DESKTOP_SETTINGS_LANGUAGE.text(l)))
                    .child(self.language_button(o, cx)),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_WORKSPACE_CORNERS.text(l)))
                    .child(self.corner_choices(o, cx)),
            )
            .child(
                section(p)
                    .child(self.reset_heading(
                        gui::GUI_WORKSPACE_NAVIGATION,
                        gui::GUI_STYLE_RESET_CURRENT,
                        defaults,
                        cx,
                    ))
                    .child(switch(
                        "appearance-sidebar",
                        gui::GUI_WORKSPACE_RAIL,
                        o.collapsed,
                        rail,
                    ))
                    .when(style.summary, |el| {
                        el.child(switch(
                            "appearance-summary",
                            gui::GUI_STYLE_SUMMARY,
                            o.summary(),
                            summary,
                        ))
                        .child(note(l, p, gui::GUI_STYLE_WIDE))
                    })
                    .when(!style.summary, |el| {
                        el.child(note(l, p, gui::GUI_STYLE_NO_SUMMARY))
                    }),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_WORKSPACE_DENSITY.text(l)))
                    .child(self.density_choices(o, cx)),
            )
            .child(
                section(p)
                    .child(self.reset_heading(
                        gui::GUI_WORKSPACE_COLUMNS,
                        gui::GUI_STYLE_RESET_VIEW,
                        view,
                        cx,
                    ))
                    .child(switch(
                        "appearance-ports",
                        gui::GUI_DESKTOP_PORTS,
                        o.show_ports,
                        ports,
                    ))
                    .child(switch(
                        "appearance-age",
                        gui::GUI_DESKTOP_AGE,
                        o.show_age,
                        age,
                    ))
                    .child(switch(
                        "appearance-id",
                        gui::GUI_WORKSPACE_ID,
                        o.show_id,
                        id,
                    ))
                    .child(note(l, p, gui::GUI_WORKSPACE_BREAKPOINT)),
            )
    }

    pub(in crate::desktop) fn appearance_panel(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let edit = self.editor.as_ref()?;
        if edit.selector.is_some() {
            return None;
        }
        let (l, p, o) = (self.locale, self.palette, self.current_options(cx));
        let invalid = edit.invalid(cx);
        let accent = color(p, ColorToken::AccentDefault);
        let rule = color(p, ColorToken::WorkspaceRule);
        let mut reset = Options::default();
        reset.language = o.language;
        reset.overview = o.overview;
        if edit.show_overview {
            reset = o;
            reset.overview = Default::default();
            reset.overview.pins = o.overview.pins;
        }
        let header = row(l)
            .w_full()
            .justify_between()
            .flex_shrink_0()
            .child(
                row(l)
                    .gap_2()
                    .child(
                        svg()
                            .path(if edit.show_overview {
                                "icons/layout-dashboard.svg"
                            } else {
                                "icons/palette.svg"
                            })
                            .size(px(21.))
                            .text_color(accent),
                    )
                    .child(
                        label(
                            l,
                            if edit.show_overview {
                                gui::GUI_DASHBOARD_SETTINGS
                            } else {
                                gui::GUI_DESKTOP_SETTINGS_APPEARANCE
                            }
                            .text(l),
                        )
                        .text_size(ui_size(19.)),
                    ),
            )
            .child(
                if edit.show_overview {
                    controls::icon_action(
                        controls::with_icon(
                            self.option_control(gui::GUI_STYLE_RESET_ALL, None, reset, cx)
                                .ghost(),
                            "icons/rotate-ccw.svg",
                        ),
                        gui::GUI_STYLE_RESET_ALL.text(l),
                    )
                } else {
                    self.option_button(gui::GUI_STYLE_RESET_ALL, reset, cx)
                }
                .text_color(color(p, ColorToken::TextMuted)),
            );
        let tabs = row(l).w_full().flex_shrink_0().children(
            [
                (gui::GUI_WORKSPACE_COLORS, false, "icons/swatch-book.svg"),
                (
                    gui::GUI_WORKSPACE_LAYOUT,
                    true,
                    "icons/layout-dashboard.svg",
                ),
            ]
            .map(|(key, layout, icon)| {
                let active = layout == edit.show_layout;
                let ink = if active {
                    accent
                } else {
                    color(p, ColorToken::TextMuted)
                };
                Button::new(key.text(l))
                    .ghost()
                    .toggled(active)
                    .accessibility_label(key.text(l))
                    .disabled(edit.saving || (layout && invalid))
                    .flex_1()
                    .h(px(controls::ACTION))
                    .p_0()
                    .rounded(px(10.))
                    .child(
                        row(l)
                            .w_full()
                            .h_full()
                            .gap_2()
                            .justify_center()
                            .border_b_2()
                            .border_color(if active { accent } else { rule })
                            .text_color(ink)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(svg().path(icon).size(px(16.)).text_color(ink))
                            .child(key.text(l)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(edit) = this.editor.as_mut() {
                            edit.show_layout = layout;
                            cx.notify();
                        }
                    }))
            }),
        );
        let content = if edit.show_overview {
            self.inspector_overview(o, cx)
        } else if edit.show_layout {
            self.inspector_layout(o, cx)
        } else {
            self.inspector_colors(edit, o, cx)
        };
        let footer = row(l)
            .gap_2()
            .pt_3()
            .border_t_1()
            .border_color(rule)
            .flex_shrink_0()
            .child(
                controls::secondary(controls::ActionIcon::Close.button("appearance-cancel"))
                    .label(gui::GUI_DESKTOP_CANCEL.text(l))
                    .flex_1()
                    .disabled(edit.saving)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.dismiss_editor(false, window, cx)),
                    ),
            )
            .child(
                controls::primary(controls::ActionIcon::Confirm.button("appearance-apply"))
                    .label(gui::GUI_WORKSPACE_APPLY.text(l))
                    .flex_1()
                    .disabled(edit.saving || invalid)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.dismiss_editor(true, window, cx)),
                    ),
            );
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p(px(PANEL_INSET))
                .w(px(PANEL_WIDTH))
                .h_full()
                .flex_shrink_0()
                .bg(color(p, ColorToken::Workspace))
                .rounded(px(22.))
                .margin_start(px(8.), cx)
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    let key = &event.keystroke;
                    if key.key == "enter"
                        && key.modifiers.platform
                        && !key.modifiers.alt
                        && !key.modifiers.control
                        && !key.modifiers.shift
                    {
                        this.dismiss_editor(true, window, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(header)
                .when(!edit.show_overview, |v| {
                    v.child(self.style_dropdown(
                        edit,
                        o,
                        edit.saving || invalid,
                        preview::Viewport::new(window, self.display),
                        cx,
                    ))
                    .child(tabs)
                })
                .child(crate::desktop::inset_scroll(
                    if edit.show_overview {
                        "inspector-overview"
                    } else if edit.show_layout {
                        "inspector-layout"
                    } else {
                        "inspector-colors"
                    },
                    controls::reveal(content.pb_2().flex_shrink_0(), "panel-section"),
                    PANEL_INSET,
                    cx,
                ))
                .children(edit.error.then(|| {
                    note(l, p, gui::GUI_WORKSPACE_SAVE_ERROR)
                        .text_color(color(p, ColorToken::StatusError))
                }))
                .child(footer),
        )
    }
}

impl Desktop {
    fn inspector_overview(&self, o: Options, cx: &Context<Self>) -> Div {
        let (l, p, b) = (self.locale, self.palette, o.overview);
        let mut list = group().child(label(l, gui::GUI_DASHBOARD_SECTIONS.text(l)));
        for (i, n) in b.order.into_iter().enumerate() {
            let name = crate::desktop::overview::sections()[usize::from(n)].text(l);
            let hidden = b.hidden & (1 << n) != 0;
            let wide = b.wide & (1 << n) != 0;
            let mut line = row(l).w_full().gap_1().child(
                label(l, name)
                    .flex_1()
                    .min_w_0()
                    .when(hidden, |v| v.text_color(color(p, ColorToken::TextMuted))),
            );
            for (j, (key, path, disabled)) in [
                (
                    if hidden {
                        gui::GUI_DASHBOARD_SHOW
                    } else {
                        gui::GUI_DASHBOARD_HIDE
                    },
                    if hidden {
                        "icons/eye-off.svg"
                    } else {
                        "icons/eye.svg"
                    },
                    false,
                ),
                (
                    if wide {
                        gui::GUI_DASHBOARD_HALF
                    } else {
                        gui::GUI_DASHBOARD_FULL
                    },
                    if wide {
                        "icons/columns-2.svg"
                    } else {
                        "icons/rectangle-horizontal.svg"
                    },
                    hidden,
                ),
                (gui::GUI_DESKTOP_MOVE_UP, "icons/arrow-up.svg", i == 0),
                (
                    gui::GUI_DESKTOP_MOVE_DOWN,
                    "icons/arrow-down.svg",
                    i + 1 == b.order.len(),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if hidden && j != 0 {
                    // Keep the visibility toggle in the same column as its peers.
                    line = line.child(div().w(px(controls::ACTION)).flex_shrink_0());
                    continue;
                }
                let mut next = o;
                match j {
                    0 => next.overview.hidden ^= 1 << n,
                    1 => next.overview.wide ^= 1 << n,
                    2 if i > 0 => next.overview.order.swap(i, i - 1),
                    3 if i + 1 < b.order.len() => next.overview.order.swap(i, i + 1),
                    _ => {}
                }
                let tip = key.text(l);
                line =
                    line.child(
                        controls::icon_action(
                            Button::new(("widget", usize::from(n) * 4 + j)).ghost(),
                            format!("{tip} · {name}"),
                        )
                        .disabled(disabled || self.editor_saving())
                        .child(svg().path(path).size(px(16.)).text_color(color(
                            p,
                            if j == 1 && wide || j == 0 && !hidden {
                                ColorToken::AccentDefault
                            } else {
                                ColorToken::TextMuted
                            },
                        )))
                        .on_click(cx.listener(
                            move |this, _, window, cx| this.apply_options(next, window, cx),
                        )),
                    );
            }
            list = list.child(line);
        }
        group()
            .gap_3()
            .child(list)
            .child(
                section(p)
                    .child(label(l, gui::GUI_DASHBOARD_MONITOR.text(l)))
                    .child(
                        self.segments(
                            [
                                (gui::GUI_DASHBOARD_ON, true),
                                (gui::GUI_DASHBOARD_OFF, false),
                            ]
                            .map(|(k, v)| {
                                let mut next = o;
                                next.overview.monitoring = v;
                                (k, b.monitoring == v, next)
                            }),
                            cx,
                        ),
                    ),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_DASHBOARD_RANGE.text(l)))
                    .child(
                        self.segments(
                            [
                                (gui::GUI_DASHBOARD_SHORT, 15),
                                (gui::GUI_DASHBOARD_MEDIUM, 30),
                                (gui::GUI_DASHBOARD_LONG, 60),
                            ]
                            .map(|(k, v)| {
                                let mut next = o;
                                next.overview.seconds = v;
                                (k, b.seconds == v, next)
                            }),
                            cx,
                        ),
                    ),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_WORKSPACE_DENSITY.text(l)))
                    .child(
                        self.segments(
                            [
                                (gui::GUI_STYLE_COMFORTABLE, false),
                                (gui::GUI_STYLE_COMPACT, true),
                            ]
                            .map(|(k, v)| {
                                let mut next = o;
                                next.overview.compact = v;
                                (k, b.compact == v, next)
                            }),
                            cx,
                        ),
                    ),
            )
            .child(
                section(p)
                    .child(label(l, gui::GUI_DASHBOARD_PINS.text(l)))
                    .child(note(l, p, gui::GUI_DASHBOARD_PIN_HELP))
                    .child(self.dashboard_pins(cx)),
            )
    }
}
