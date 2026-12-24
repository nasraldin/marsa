//! A single, reversible style draft shared by setup and Appearance. The diagrams
//! and one six-row example are stateless GPUI elements. No live inventories,
//! navigation subscriptions or per-layout entities are constructed here.
use super::*;
use marsa_ui::{
    FocusTrapElement as _,
    gpui::{KeyDownEvent, img, svg},
};
use workspace::layouts::ALL;

pub(super) struct Selector {
    onboarding: bool,
    personalize: bool,
    focus: FocusHandle,
    selected: FocusHandle,
}

// Shortcuts follow discovery order, while persistence always uses layout identity.
fn keyboard_target(id: marsa_ui::preferences::WorkspaceDesign, key: &str) -> Option<usize> {
    let current = ALL.iter().position(|layout| layout.id == id)?;
    match key {
        "down" => Some((current + 1) % ALL.len()),
        "up" => Some(current.checked_sub(1).unwrap_or(ALL.len() - 1)),
        digit => digit
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
            .filter(|n| *n < ALL.len()),
    }
}

impl Desktop {
    pub(in crate::desktop) fn selecting_style(&self) -> bool {
        self.editor
            .as_ref()
            .is_some_and(|edit| edit.selector.is_some())
    }

    pub(in crate::desktop) fn select_style(
        &mut self,
        onboarding: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use marsa_ui::gpui_component::WindowExt as _;
        if !PREVIEW
            || window.has_active_dialog(cx)
            || self.onboarding.is_some()
            || self.selecting_style()
            || self.palette_open
        {
            return;
        }
        if self.editor.is_none() {
            self.edit_appearance(window, cx);
        }
        let Some(edit) = &mut self.editor else {
            return;
        };
        if edit.saving || edit.invalid(cx) {
            return;
        }
        let selected = cx.focus_handle();
        selected.focus(window, cx);
        edit.selector = Some(Selector {
            onboarding,
            personalize: false,
            focus: cx.focus_handle(),
            selected,
        });
        cx.notify();
    }

    pub(super) fn choose_style(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(style) = ALL.get(index) else {
            return;
        };
        let mut next = self.current_options(cx);
        next.select(style.id);
        if let Some(selector) = self.editor.as_ref().and_then(|e| e.selector.as_ref()) {
            selector.selected.focus(window, cx);
        }
        self.apply_options(next, window, cx);
    }

    /// Move between styles and their optional appearance choices within this draft.
    pub(in crate::desktop) fn style_personalize(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor_saving() {
            return;
        }
        if let Some(s) = self.editor.as_mut().and_then(|e| e.selector.as_mut()) {
            s.personalize = !s.personalize;
            if s.personalize {
                s.focus.focus(window, cx);
            } else {
                s.selected.focus(window, cx);
            }
            cx.notify();
        }
    }

    fn selector_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if self.editor_saving() || key.modifiers.alt || key.modifiers.control || key.modifiers.shift
        {
            return;
        }
        if key.modifiers.platform {
            if key.key == "enter" {
                self.dismiss_editor(true, window, cx);
                cx.stop_propagation();
            }
            return;
        }
        let Some(selector) = self.editor.as_ref().and_then(|e| e.selector.as_ref()) else {
            return;
        };
        if selector.personalize
            || (matches!(key.key.as_str(), "up" | "down") && !selector.selected.is_focused(window))
        {
            return;
        }
        let Some(index) = keyboard_target(self.options.design, key.key.as_str()) else {
            return;
        };
        self.choose_style(index, window, cx);
        cx.stop_propagation();
    }

    pub(in crate::desktop) fn style_selector(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let edit = self.editor.as_ref()?;
        let selector = edit.selector.as_ref()?;
        let (p, l, o) = (self.palette, self.locale, self.current_options(cx));
        let viewport = preview::Viewport::new(window, self.display);
        let short = window.viewport_size().height < px(750.);
        let narrow = window.viewport_size().width < px(1120.);
        let onboard = selector.onboarding;
        let personalize = selector.personalize;
        let heading = if onboard {
            gui::GUI_STYLE_WELCOME
        } else {
            gui::GUI_STYLE_TITLE
        };
        let muted = color(p, ColorToken::TextMuted);
        let note = |key: marsa_ui::TextKey| {
            align(div().text_color(muted).text_size(ui_size(14.)), l).child(key.text(l))
        };
        let title = row(l)
            .gap_4()
            .child(
                img(marsa_ui::MARSA_MARK)
                    .size(px(if short { 48. } else { 68. }))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(
                        align(
                            div()
                                .line_height(ui_size(if short { 36. } else { 44. }))
                                .text_size(ui_size(if short { 26. } else { 32. }))
                                .font_weight(FontWeight::SEMIBOLD),
                            l,
                        )
                        .child(heading.text(l)),
                    )
                    .child(note(if onboard {
                        gui::GUI_STYLE_LATER
                    } else {
                        gui::GUI_STYLE_LIVE
                    })),
            )
            .child(self.language_button(o, cx));

        let mut previous = o;
        previous.select(edit.original.design);
        let mut defaults = o;
        defaults.select(Default::default());
        defaults.reset_workspace();
        defaults.reset_appearance();
        defaults.corners = PageCorners::default();
        defaults.compact = false;
        let options = if personalize {
            let style = layout(o.design);
            let scaled = rem_size(self.display.ui_font_size) > 16.;
            let section = |key, controls: Div| {
                let heading = note(key)
                    .text_color(color(p, ColorToken::TextPrimary))
                    .font_weight(FontWeight::SEMIBOLD);
                if short && !scaled {
                    // Use the available width before letting the middle scroll.
                    row(l)
                        .gap_2()
                        .child(heading.w(px(90.)).flex_shrink_0())
                        .child(controls.flex_1().min_w_0())
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(heading)
                        .child(controls)
                }
            };
            div()
                .flex()
                .flex_col()
                .min_h(px(if short { 316. } else { 400. }))
                .justify_between()
                .gap_3()
                .child(
                    row(l)
                        .gap_3()
                        .when(!short && !scaled, |el| {
                            el.child(viewport.thumbnail(o, l, p))
                        })
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(ui_size(18.))
                                .child(style.name.text(l)),
                        )
                        .child(selection_mark(p)),
                )
                .child(section(gui::GUI_WORKSPACE_THEME, self.theme_choices(o, cx)))
                .child(section(
                    gui::GUI_WORKSPACE_PRESETS,
                    self.preset_choices(o, cx),
                ))
                .child(section(
                    gui::GUI_WORKSPACE_CORNERS,
                    self.corner_choices(o, cx),
                ))
                .child(section(
                    gui::GUI_WORKSPACE_DENSITY,
                    self.density_choices(o, cx),
                ))
        } else {
            div().child(
                div()
                    .id("style-choices")
                    .role(gpui::accesskit::Role::RadioGroup)
                    .aria_orientation(gpui::accesskit::Orientation::Vertical)
                    .aria_label(gui::GUI_STYLE_TITLE.text(l))
                    .child(self.style_rows(o, viewport, short, &selector.selected, cx)),
            )
        };
        let toolbar = row(l)
            .justify_between()
            .gap_2()
            .flex_wrap()
            .child(if onboard {
                self.option_button(gui::GUI_STYLE_DEFAULTS, defaults, cx)
            } else {
                self.option_button(gui::GUI_STYLE_PREVIOUS, previous, cx)
                    .disabled(edit.saving || o.design == previous.design)
            })
            .child(
                controls::with_icon(
                    controls::tool(Button::new("style-tune")).secondary().px_2(),
                    if personalize {
                        direction::BACK_ICON
                    } else {
                        "icons/palette.svg"
                    },
                )
                .label(
                    if personalize {
                        gui::GUI_SETUP_BACK
                    } else {
                        gui::GUI_STYLE_PERSONALIZE
                    }
                    .text(l),
                )
                .disabled(edit.saving)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.style_personalize(window, cx);
                })),
            );

        let middle = row(l)
            .w_full()
            .when(rem_size(self.display.ui_font_size) > 16., |el| {
                el.padding_end(px(12.), cx)
            })
            .items_start()
            .gap(px(if narrow { 20. } else { 32. }))
            .child(
                div()
                    .w(px(if narrow { 354. } else { 394. }))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(options)
                    .child(toolbar),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(controls::reveal(
                        viewport
                            .sample(o, l, p, cx)
                            .id("style-example")
                            .role(gpui::accesskit::Role::Image)
                            .aria_label(gui::GUI_STYLE_SAMPLE.text(l))
                            .aria_description(layout(o.design).description.text(l)),
                        layout(o.design).name.text(l),
                    ))
                    .child(
                        row(l)
                            .justify_between()
                            .flex_wrap()
                            .gap_2()
                            .child(note(gui::GUI_STYLE_SAMPLE))
                            .when(!personalize, |r| r.child(note(gui::GUI_STYLE_KEYS))),
                    ),
            );
        let actions = row(l)
            .w_full()
            .justify_between()
            .gap_2()
            .flex_wrap()
            .child(
                controls::secondary(Button::new("style-cancel"))
                    .when(!onboard, |b| controls::with_icon(b, "icons/x.svg"))
                    .min_w(px(112.))
                    .label(
                        if onboard {
                            gui::GUI_STYLE_SKIP
                        } else {
                            gui::GUI_DESKTOP_CANCEL
                        }
                        .text(l),
                    )
                    .disabled(edit.saving)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.dismiss_editor(false, window, cx);
                    })),
            )
            .children(edit.error.then(|| {
                note(gui::GUI_WORKSPACE_SAVE_ERROR).text_color(color(p, ColorToken::StatusError))
            }))
            .child(
                row(l)
                    .gap_3()
                    .children((!onboard).then(|| {
                        controls::secondary(controls::ActionIcon::Back.button("style-appearance"))
                            .disabled(edit.saving)
                            .label(gui::GUI_STYLE_RETURN.text(l))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(edit) = &mut this.editor {
                                    edit.selector = None;
                                    edit.style_entry.focus(window, cx);
                                    cx.notify();
                                }
                            }))
                    }))
                    .child(
                        controls::primary(
                            (if onboard {
                                controls::ActionIcon::Next
                            } else {
                                controls::ActionIcon::Confirm
                            })
                            .button("style-apply"),
                        )
                        .min_w(px(112.))
                        .label(
                            if onboard {
                                gui::GUI_DESKTOP_CONTINUE
                            } else {
                                gui::GUI_WORKSPACE_APPLY
                            }
                            .text(l),
                        )
                        .disabled(edit.saving || edit.invalid(cx))
                        .on_click(
                            cx.listener(|this, _, window, cx| {
                                this.dismiss_editor(true, window, cx)
                            }),
                        ),
                    ),
            );
        let gap = if short { 10. } else { 26. };
        Some(
            Role::Body
                .with_ui_font(l == Locale::Arabic, self.display.ui_font)
                .apply(div())
                .size_full()
                .pt(px(50.))
                .pb(px(gap))
                .px(px(if narrow { 16. } else { 40. }))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .capture_key_down(cx.listener(Self::selector_key))
                .child(
                    div()
                        .max_w(px(1200.))
                        .w_full()
                        .max_h_full()
                        .flex()
                        .flex_col()
                        .gap(px(gap))
                        .p(px(if short {
                            16.
                        } else if narrow {
                            20.
                        } else {
                            36.
                        }))
                        .bg(color(p, ColorToken::Workspace))
                        .rounded(px(26.))
                        .child(title.flex_shrink_0())
                        .child(
                            div()
                                .id("style-options")
                                .min_h_0()
                                .overflow_y_scrollbar()
                                .child(middle),
                        )
                        .child(
                            actions
                                .flex_shrink_0()
                                .border_t_1()
                                .border_color(color(p, ColorToken::WorkspaceRule))
                                .pt(px(gap)),
                        ),
                )
                .focus_trap("workspace-selector", &selector.focus)
                .role(gpui::accesskit::Role::Dialog)
                .aria_label(heading.text(l)),
        )
    }

    fn style_rows(
        &self,
        o: Options,
        viewport: preview::Viewport,
        short: bool,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> Div {
        let (p, l) = (self.palette, self.locale);
        let scale = rem_size(self.display.ui_font_size) / 16.;
        let height = (if short { 76. } else { 94. }) + 36. * (scale - 1.).max(0.);
        div()
            .flex()
            .flex_col()
            .gap(px(if short { 4. } else { 8. }))
            .children(ALL.iter().enumerate().map(|(index, style)| {
                let selected = o.design == style.id;
                let name = style.name.text(l);
                let description = style.description.text(l);
                let mut next = o;
                next.select(style.id);
                Button::new(("style-choice", index))
                    .ghost()
                    .h(px(height))
                    .w_full()
                    .rounded(px(16.))
                    .px_3()
                    .disabled(self.editor_saving())
                    .role(gpui::accesskit::Role::RadioButton)
                    .tab_stop(selected)
                    .when(selected, |button| button.track_focus(focus))
                    .selected(selected)
                    .aria_selected(selected)
                    .toggled(selected)
                    .accessibility_label(format!("{name}. {description}"))
                    .border_1()
                    .border_color(if selected {
                        color(p, ColorToken::AccentDefault)
                    } else {
                        color(p, ColorToken::BorderSubtle)
                    })
                    .when(selected, |b| b.bg(color(p, ColorToken::AccentSubtle)))
                    .child(
                        row(l)
                            .w_full()
                            .gap_3()
                            .child(viewport.thumbnail(next, l, p))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        row(l)
                                            .gap_2()
                                            .text_size(ui_size(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(color(
                                                p,
                                                if selected {
                                                    ColorToken::AccentDefault
                                                } else {
                                                    ColorToken::TextPrimary
                                                },
                                            ))
                                            .child(name)
                                            .children(selected.then(|| selection_mark(p))),
                                    )
                                    .child(
                                        align(
                                            div()
                                                .text_size(ui_size(13.))
                                                .line_height(ui_size(19.))
                                                .whitespace_normal()
                                                .text_color(color(p, ColorToken::TextMuted)),
                                            l,
                                        )
                                        .child(description),
                                    ),
                            ),
                    )
                    .on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.choose_style(index, window, cx)
                        }),
                    )
            }))
    }
}

/// A fixed success colour separates the current style from hover and theme accents.
pub(in crate::desktop) fn selection_mark(p: Palette) -> Div {
    div()
        .size(px(20.))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(color(p, ColorToken::StatusRunning))
        .child(
            svg()
                .path("icons/check.svg")
                .size(px(14.))
                .text_color(color(p, ColorToken::Workspace)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_wraps_in_both_directions_and_rejects_out_of_range_keys() {
        for (i, style) in ALL.iter().enumerate() {
            assert_eq!(
                keyboard_target(style.id, "up"),
                Some((ALL.len() + i - 1) % ALL.len())
            );
            assert_eq!(keyboard_target(style.id, "down"), Some((i + 1) % ALL.len()));
            assert_eq!(keyboard_target(style.id, &(i + 1).to_string()), Some(i));
            for key in ["0", "tab", "escape", &(ALL.len() + 1).to_string()] {
                assert_eq!(keyboard_target(style.id, key), None);
            }
        }
    }
}
