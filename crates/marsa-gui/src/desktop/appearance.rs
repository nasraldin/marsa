//! A live, reversible inspector for the opt-in workspace. It edits only the
//! presentation record. Engine settings, credentials and selections stay put.
mod selector;

use super::*;
use crate::screens::common::{align, resource_input};
#[cfg(test)]
use marsa_ui::preferences::WorkspaceDesign;
use marsa_ui::{
    direction::{self, LogicalStyle as _},
    gpui::{Div, FontWeight, linear_color_stop, linear_gradient},
    gpui_component::{Disableable as _, Selectable as _, input::InputEvent},
    preferences::{BackgroundStyle, WorkspacePreferences as Options},
    tokens::{typography::ui_size, workspace::Density},
};
use workspace::layouts::layout;

const THEMES: [(marsa_ui::TextKey, Theme); 3] = [
    (gui::GUI_DESKTOP_SYSTEM, Theme::System),
    (gui::GUI_DESKTOP_LIGHT, Theme::Light),
    (gui::GUI_DESKTOP_DARK, Theme::Dark),
];
const PRESETS: [(marsa_ui::TextKey, AccentColor); 4] = [
    (gui::GUI_WORKSPACE_DEFAULT, AccentColor::Coral),
    (gui::GUI_ACCENT_OCEAN, AccentColor::Ocean),
    (gui::GUI_ACCENT_FERN, AccentColor::Fern),
    (gui::GUI_ACCENT_VIOLET, AccentColor::Violet),
];

pub(super) struct Editor {
    selector: Option<selector::Selector>,
    original: Options,
    pub(super) inputs: [Entity<InputState>; 2],
    _subscriptions: [Subscription; 2],
    style_entry: FocusHandle,
    #[cfg(feature = "qualification")]
    reverse_focus: FocusHandle,
    previous: Option<WeakFocusHandle>,
    saving: bool,
    error: bool,
}

impl Editor {
    pub(super) fn invalid(&self, cx: &App) -> bool {
        self.inputs.iter().any(|field| {
            let value = field.read(cx).value();
            !value.is_empty() && Options::parse_hex(&value).is_none()
        })
    }
}

fn hex(value: Option<[u8; 3]>) -> String {
    value
        .map(|[r, g, b]| format!("#{r:02X}{g:02X}{b:02X}"))
        .unwrap_or_default()
}

pub(super) fn background(palette: Palette, options: Options) -> gpui::Background {
    let [tint, neutral] = palette.workspace_wash(
        options.design,
        options.background,
        options.soft_gradient && options.style == BackgroundStyle::Gradient,
    );
    match options.style {
        BackgroundStyle::Solid => gpui::solid_background(neutral),
        BackgroundStyle::Tint => gpui::solid_background(tint),
        BackgroundStyle::Gradient => linear_gradient(
            layout(options.design).gradient_angle,
            linear_color_stop(
                if options.reverse_gradient {
                    neutral
                } else {
                    tint
                },
                0.,
            ),
            linear_color_stop(
                if options.reverse_gradient {
                    tint
                } else {
                    neutral
                },
                1.,
            ),
        ),
    }
}

/// A single vector contour behind the horizontal navigation. Fixed paint
/// complexity, no animation, no texture and no interference with hit testing.
pub(super) fn wave(p: Palette, o: Options) -> Option<impl IntoElement> {
    use gpui::{PathBuilder, canvas, point};
    (layout(o.design).wave && o.style == BackgroundStyle::Gradient).then(|| {
        canvas(
            |_, _, _| (),
            move |area, _, window, _| {
                let pt = |x: f32, y: f32| {
                    point(area.origin.x + area.size.width * x, area.origin.y + px(y))
                };
                for (delta, role) in [(0., ColorToken::AccentSubtle), (20., ColorToken::Workspace)]
                {
                    let mut path = PathBuilder::fill();
                    path.move_to(pt(0., 85. + delta));
                    path.cubic_bezier_to(
                        pt(0.58, 53. + delta),
                        pt(0.24, 12. + delta),
                        pt(0.32, 151. + delta),
                    );
                    path.cubic_bezier_to(
                        pt(1., 64. + delta),
                        pt(0.82, -36. + delta),
                        pt(0.82, 85. + delta),
                    );
                    path.line_to(pt(1., 160.));
                    path.line_to(pt(0., 160.));
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(
                            path,
                            color(p, role).opacity(if o.soft_gradient { 0.20 } else { 0.48 }),
                        );
                    }
                }
            },
        )
        .absolute()
        .w_full()
        .h(px(160.))
    })
}

impl Desktop {
    pub(super) fn current_options(&self, cx: &App) -> Options {
        let mut options = self.options;
        if options.collapsed != self.collapsed {
            options.set_collapsed(self.collapsed);
        }
        options.compact = workspace::density(cx) == Density::Compact;
        options.accent = self.accent;
        options.theme = self.appearance_preference;
        options.language =
            if options.language == Language::System && self.locale == self.system_locale {
                Language::System
            } else if self.locale == Locale::Arabic {
                Language::Arabic
            } else {
                Language::English
            };
        options
    }

    pub(super) fn apply_options(
        &mut self,
        options: Options,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor_saving() {
            return;
        }
        if options.containers != self.options.containers {
            self.containers.update(cx, |view, cx| {
                view.set_resource_view(options.containers, cx)
            });
        }
        self.options = options;
        self.appearance_preference = options.theme;
        self.accent = options.accent;
        self.collapsed = options.collapsed;
        let locale = match options.language {
            Language::English => Locale::EnglishUs,
            Language::Arabic => Locale::Arabic,
            Language::System => self.system_locale,
        };
        if self.locale != locale {
            self.locale = locale;
            direction::set_locale(locale, cx);
        }
        workspace::set_columns(options, cx);
        workspace::set_density(
            if options.compact {
                Density::Compact
            } else {
                Density::Comfortable
            },
            cx,
        );
        self.sync_appearance(window, cx);
        cx.notify();
    }

    pub(super) fn edit_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use marsa_ui::gpui_component::WindowExt as _;
        if window.has_active_dialog(cx) || self.palette_open || self.onboarding.is_some() {
            return;
        }
        if self.editor.is_some() {
            self.dismiss_editor(false, window, cx);
            return;
        }
        let original = self.current_options(cx);
        let inputs = [original.custom_accent, original.background].map(|v| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("#RRGGBB")
                    .default_value(hex(v))
                    .validate(|s, _| s.len() <= 7)
            })
        });
        let subscriptions = [0usize, 1].map(|i| {
            cx.subscribe_in(
                &inputs[i],
                window,
                move |this, field, event: &InputEvent, window, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    let Some(editor) = &mut this.editor else {
                        return;
                    };
                    let value = field.read(cx).value();
                    let parsed = Options::parse_hex(&value);
                    if editor.saving {
                        return;
                    }
                    if !value.is_empty() && parsed.is_none() {
                        cx.notify();
                        return;
                    }
                    let mut next = this.current_options(cx);
                    if i == 0 {
                        next.custom_accent = parsed;
                    } else {
                        if next.background == parsed {
                            // Clearing an invalid value can re-enable Apply even when
                            // the last valid background was already empty.
                            cx.notify();
                            return;
                        }
                        next.background = parsed;
                        if parsed.is_some() && next.style == BackgroundStyle::Solid {
                            next.style = BackgroundStyle::Tint;
                        }
                    }
                    this.apply_options(next, window, cx);
                },
            )
        });
        let style_entry = cx.focus_handle();
        let previous = window.focused(cx).map(|h| h.downgrade());
        style_entry.focus(window, cx);
        self.editor = Some(Editor {
            selector: None,
            original,
            inputs,
            _subscriptions: subscriptions,

            style_entry,
            #[cfg(feature = "qualification")]
            reverse_focus: cx.focus_handle(),
            previous,
            saving: false,
            error: false,
        });
        cx.notify();
    }

    pub(super) fn dismiss_editor(
        &mut self,
        save: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.editor.as_ref() else {
            return;
        };
        if editor.saving {
            return;
        }
        if save {
            if editor.invalid(cx) {
                return;
            }
            let options = self.current_options(cx);
            if let Some(path) = profile_path() {
                if let Some(edit) = &mut self.editor {
                    edit.saving = true;
                }
                let write = next_write();
                let job = cx
                    .background_executor()
                    .spawn(async move { write_profile(&path, options, write).is_ok() });
                cx.spawn_in(window, async move |this, cx| {
                    let saved = job.await;
                    let _ = this.update_in(cx, |this, window, cx| {
                        if let Some(edit) = &mut this.editor {
                            edit.saving = false;
                            edit.error = !saved;
                        }
                        if saved {
                            this.profile_notice = None;
                            this.close_editor(window, cx);
                        }
                        cx.notify();
                    });
                })
                .detach();
                return;
            }
        } else {
            self.apply_options(editor.original, window, cx);
        }
        self.close_editor(window, cx);
    }

    fn close_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let previous = self
            .editor
            .take()
            .and_then(|e| e.previous)
            .and_then(|f| f.upgrade());
        previous.as_ref().unwrap_or(&self.focus).focus(window, cx);
        cx.notify();
    }

    pub(super) fn editor_saving(&self) -> bool {
        self.editor.as_ref().is_some_and(|edit| edit.saving)
    }

    /// Start the keyboard qualification at the real button, independent of
    /// how many appearance controls precede it in the current layout.
    #[cfg(feature = "qualification")]
    pub(super) fn focus_reverse(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(edit) = &self.editor {
            edit.reverse_focus.focus(window, cx);
        }
    }

    // Preserve partially typed colours while adjusting unrelated controls.
    fn option_button(
        &self,
        key: marsa_ui::TextKey,
        active: Option<bool>,
        next: Options,
        cx: &Context<Self>,
    ) -> Button {
        let label = key.text(self.locale);
        let reset = [
            gui::GUI_STYLE_RESET_COLORS,
            gui::GUI_STYLE_DEFAULTS,
            gui::GUI_STYLE_RESET_ALL,
        ]
        .contains(&key);
        Button::new(label)
            .ghost()
            .h(px(32.))
            .px_2()
            .label(label)
            .accessibility_label(label)
            .disabled(self.editor_saving())
            .when_some(active, |button, on| button.selected(on).toggled(on))
            .when(active == Some(true), |b| {
                b.icon(IconName::Check)
                    .bg(color(self.palette, ColorToken::AccentSubtle))
                    .text_color(color(self.palette, ColorToken::AccentDefault))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                let Some(edit) = &this.editor else {
                    return;
                };
                if edit.saving {
                    return;
                }
                let current = [this.options.custom_accent, this.options.background];
                for (i, value) in [next.custom_accent, next.background]
                    .into_iter()
                    .enumerate()
                {
                    if reset || current[i] != value {
                        let field = &edit.inputs[i];
                        let v = hex(value);
                        if field.read(cx).value().as_ref() != v {
                            field.update(cx, |state, cx| state.set_value(v, window, cx));
                        }
                    }
                }
                this.apply_options(next, window, cx);
            }))
    }

    fn language_button(&self, mut next: Options, cx: &Context<Self>) -> Button {
        let label = if self.locale == Locale::Arabic {
            next.language = Language::English;
            gui::GUI_LANGUAGE_ENGLISH_US_AUTONYM
        } else {
            next.language = Language::Arabic;
            gui::GUI_LANGUAGE_ARABIC_AUTONYM
        };
        self.option_button(label, None, next, cx)
    }

    fn theme_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        row(self.locale)
            .gap_2()
            .flex_wrap()
            .children(THEMES.map(|(key, theme)| {
                let mut next = o;
                next.theme = theme;
                self.option_button(key, Some(o.theme == theme), next, cx)
                    .w(px(96.))
            }))
    }

    fn preset_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        row(self.locale)
            .gap_2()
            .flex_wrap()
            .children(PRESETS.map(|(key, accent)| {
                let mut next = o;
                next.accent = accent;
                next.custom_accent = None;
                self.option_button(
                    key,
                    Some(o.accent == accent && o.custom_accent.is_none()),
                    next,
                    cx,
                )
                .w(px(148.))
                .child(div().size(px(10.)).rounded_full().bg(color(
                    self.palette.with_accent(accent),
                    ColorToken::AccentDefault,
                )))
            }))
    }

    fn density_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        row(self.locale).gap_2().flex_wrap().children(
            [
                (
                    gui::GUI_STYLE_COMFORTABLE,
                    gui::GUI_WORKSPACE_COMFORTABLE,
                    false,
                ),
                (gui::GUI_STYLE_COMPACT, gui::GUI_WORKSPACE_COMPACT, true),
            ]
            .map(|(key, accessible_name, compact)| {
                let mut next = o;
                next.compact = compact;
                self.option_button(key, Some(o.compact == compact), next, cx)
                    .accessibility_label(accessible_name.text(self.locale))
                    .w(px(148.))
            }),
        )
    }

    pub(super) fn appearance_panel(&self, cx: &mut Context<Self>) -> Option<Div> {
        let edit = self.editor.as_ref()?;
        if edit.selector.is_some() {
            return None;
        }
        let l = self.locale;
        let p = self.palette;
        let o = self.current_options(cx);
        let title = |key: marsa_ui::TextKey| {
            align(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(ui_size(13.)),
                l,
            )
            .child(key.text(l))
        };
        let note = |key: marsa_ui::TextKey| {
            align(
                div()
                    .text_color(color(p, ColorToken::TextMuted))
                    .text_size(ui_size(12.)),
                l,
            )
            .child(key.text(l))
        };
        let line = || row(l).w_full().items_center().gap_2().flex_wrap();
        let choice = |key, active, next| self.option_button(key, Some(active), next, cx);
        let reset_button = |key, next| self.option_button(key, None, next, cx);
        let mut styles = line();
        for (key, style) in [
            (gui::GUI_WORKSPACE_GRADIENT, BackgroundStyle::Gradient),
            (gui::GUI_WORKSPACE_TINT, BackgroundStyle::Tint),
            (gui::GUI_WORKSPACE_SOLID, BackgroundStyle::Solid),
        ] {
            let mut next = o;
            next.style = style;
            styles = styles.child(choice(key, o.style == style, next));
        }
        let mut reverse = o;
        reverse.reverse_gradient = !o.reverse_gradient;
        let mut softer = o;
        softer.soft_gradient = !o.soft_gradient;
        let pair_width = px(148.);
        let mut reset = Options::default();
        reset.language = o.language;
        let mut rail = o;
        rail.set_collapsed(!o.collapsed);
        let mut columns = line();
        for (i, key) in [
            gui::GUI_DESKTOP_PORTS,
            gui::GUI_DESKTOP_AGE,
            gui::GUI_WORKSPACE_ID,
        ]
        .into_iter()
        .enumerate()
        {
            let mut next = o;
            let value = match i {
                0 => &mut next.show_ports,
                1 => &mut next.show_age,
                _ => &mut next.show_id,
            };
            let active = *value;
            *value = !active;
            columns = columns.child(choice(key, active, next));
        }
        let selected = layout(o.design);
        let mut workspace_default = o;
        workspace_default.reset_workspace();
        let mut appearance_default = o;
        appearance_default.reset_appearance();
        let mut resource_default = o;
        resource_default.reset_resource();
        let invalid = edit.invalid(cx);
        let fields = [gui::GUI_ACCENT_TITLE, gui::GUI_WORKSPACE_BACKGROUND]
            .into_iter()
            .enumerate()
            .map(|(i, key)| {
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .flex_1()
                    .min_w_0()
                    .child(title(key))
                    .child(
                        resource_input(&edit.inputs[i])
                            .rounded(px(10.))
                            .bg(color(p, ColorToken::WorkspaceRail))
                            .border_color(color(p, ColorToken::BorderSubtle))
                            .disabled(edit.saving)
                            .aria_label(key.text(l))
                            .cleanable(true),
                    )
            });
        let content = div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .padding_end(px(12.), cx)
            .child(
                line()
                    .justify_between()
                    .child(title(gui::GUI_DESKTOP_SETTINGS_LANGUAGE))
                    .child(self.language_button(o, cx)),
            )
            .child(title(gui::GUI_STYLE_TITLE))
            .child(
                line()
                    .justify_between()
                    .child(align(div().text_size(ui_size(15.)), l).child(selected.name.text(l)))
                    .child(
                        Button::new("choose-workspace")
                            .ghost()
                            .h(px(32.))
                            .track_focus(&edit.style_entry)
                            .label(gui::GUI_STYLE_CHANGE.text(l))
                            .accessibility_label(format!(
                                "{}. {}",
                                gui::GUI_STYLE_CHANGE.text(l),
                                selected.name.text(l)
                            ))
                            .text_color(color(p, ColorToken::AccentDefault))
                            .disabled(edit.saving || invalid)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.select_style(false, window, cx)
                            })),
                    ),
            )
            .child(self.theme_choices(o, cx))
            .child(title(gui::GUI_WORKSPACE_PRESETS))
            .child(self.preset_choices(o, cx))
            .child(line().children(fields))
            .child(if invalid {
                note(gui::GUI_WORKSPACE_INVALID).text_color(color(p, ColorToken::StatusError))
            } else {
                note(gui::GUI_WORKSPACE_ADJUSTED)
            })
            .child(styles)
            .when(o.style == BackgroundStyle::Gradient, |el| {
                let button =
                    choice(gui::GUI_WORKSPACE_REVERSE, o.reverse_gradient, reverse).w(pair_width);
                #[cfg(feature = "qualification")]
                let button = button.track_focus(&edit.reverse_focus);
                el.child(line().child(button).child(
                    choice(gui::GUI_WORKSPACE_SOFTEN, o.soft_gradient, softer).w(pair_width),
                ))
            })
            .child(title(gui::GUI_WORKSPACE_DENSITY))
            .child(self.density_choices(o, cx))
            .child(
                line()
                    .justify_between()
                    .child(title(if selected.horizontal {
                        gui::GUI_WORKSPACE_NAV_LABELS
                    } else {
                        gui::GUI_WORKSPACE_SIDEBAR
                    }))
                    .child(
                        marsa_ui::gpui_component::checkbox::Checkbox::new("appearance-sidebar")
                            .checked(o.collapsed)
                            .disabled(edit.saving)
                            .label(gui::GUI_WORKSPACE_RAIL.text(l))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.apply_options(rail, window, cx)
                            })),
                    ),
            )
            .when(selected.summary, |content| {
                let mut summary = o;
                summary.set_summary(!o.summary());
                content.child(
                    line()
                        .justify_between()
                        .child(
                            marsa_ui::gpui_component::checkbox::Checkbox::new("appearance-summary")
                                .checked(o.summary())
                                .disabled(edit.saving)
                                .label(gui::GUI_STYLE_SUMMARY.text(l))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.apply_options(summary, window, cx)
                                })),
                        )
                        .child(note(gui::GUI_STYLE_WIDE)),
                )
            })
            .when(!selected.summary, |content| {
                content.child(note(gui::GUI_STYLE_NO_SUMMARY))
            })
            .child(title(gui::GUI_WORKSPACE_COLUMNS))
            .child(columns)
            .child(note(gui::GUI_WORKSPACE_BREAKPOINT))
            .child(
                line()
                    .border_t_1()
                    .border_color(color(p, ColorToken::WorkspaceRule))
                    .pt_4()
                    .child(reset_button(
                        gui::GUI_STYLE_RESET_CURRENT,
                        workspace_default,
                    ))
                    .child(reset_button(gui::GUI_STYLE_RESET_VIEW, resource_default))
                    .child(reset_button(
                        gui::GUI_STYLE_RESET_COLORS,
                        appearance_default,
                    )),
            );
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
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
                // The edge-to-edge composition has no header above this panel.
                // Keep the first action below native window controls in RTL.
                .when(selected.full_bleed, |el| el.pt(px(48.)))
                .w(px(360.))
                .flex_shrink_0()
                .h_full()
                .bg(color(p, ColorToken::Workspace))
                .rounded(px(18.))
                .margin_start(px(8.), cx)
                .child(
                    line()
                        .justify_between()
                        .child(title(gui::GUI_DESKTOP_SETTINGS_APPEARANCE).text_size(ui_size(18.)))
                        .child(reset_button(gui::GUI_STYLE_RESET_ALL, reset)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(content),
                )
                .children(edit.error.then(|| {
                    note(gui::GUI_WORKSPACE_SAVE_ERROR)
                        .text_color(color(p, ColorToken::StatusError))
                }))
                .child(
                    line()
                        .justify_row_end()
                        .child(
                            Button::new("appearance-cancel")
                                .ghost()
                                .label(gui::GUI_DESKTOP_CANCEL.text(l))
                                .disabled(edit.saving)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.dismiss_editor(false, window, cx)
                                })),
                        )
                        .child(
                            Button::new("appearance-apply")
                                .primary()
                                .label(gui::GUI_WORKSPACE_APPLY.text(l))
                                .disabled(invalid || edit.saving)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.dismiss_editor(true, window, cx)
                                })),
                        ),
                ),
        )
    }
}

fn profile_path() -> Option<std::path::PathBuf> {
    if !PREVIEW
        || !cfg!(feature = "qualification")
        || std::env::var("MARSA_REVIEW").as_deref() != Ok("interactive")
    {
        return None;
    }
    std::env::var_os("MARSA_REVIEW_PROFILE").map(Into::into)
}

#[cfg(feature = "qualification")]
pub(super) fn load_profile() -> (Option<Options>, bool) {
    let Some(mut path) = profile_path() else {
        return (None, false);
    };
    if !path.exists()
        && let Some(legacy) = std::env::var_os("MARSA_REVIEW_LEGACY")
    {
        path = legacy.into();
    }
    let Some((mut options, repaired)) = read_profile(&path) else {
        return (None, path.exists());
    };
    let fallback = workspace::layouts::restore(workspace::layouts::ALL, &[], &mut options);
    (Some(options), fallback || repaired)
}

#[cfg(any(test, feature = "qualification"))]
fn read_profile(path: &std::path::Path) -> Option<(Options, bool)> {
    use std::io::Read;
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > Options::MAX_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(Options::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    Options::decode(&bytes)
        .map(|o| (o, false))
        .or_else(|| Options::recover(&bytes).map(|o| (o, true)))
}

// One preview window. Sequence at submission time so a slow worker cannot
// overwrite a newer Apply or menu change.
static LATEST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn next_write() -> u64 {
    LATEST.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

impl Desktop {
    pub(super) fn save_display(&self, cx: &mut Context<Self>) {
        if self.editor.is_some() || self.profile_notice.is_some() {
            return;
        }
        let Some(path) = profile_path() else {
            return;
        };
        let options = self.current_options(cx);
        let write = next_write();
        let job = cx
            .background_executor()
            .spawn(async move { write_profile(&path, options, write) });
        cx.spawn(async move |weak, cx| {
            if job.await.is_err() {
                let _ = weak.update(cx, |this, cx| {
                    this.profile_notice = Some(gui::GUI_WORKSPACE_SAVE_ERROR);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

fn write_profile(path: &std::path::Path, options: Options, write: u64) -> std::io::Result<()> {
    use std::io::Write;
    static COMMIT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let tmp = path.with_extension(format!("{}-{write}.tmp", std::process::id()));
    let bytes = options.encode()?;
    if bytes.len() > Options::MAX_BYTES {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut file = std::fs::File::create_new(&tmp)?;
    let commit = || -> std::io::Result<bool> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        let _guard = COMMIT.lock().map_err(|_| std::io::ErrorKind::Other)?;
        if write != LATEST.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(false);
        }
        // Keep an unrecognized or damaged file for manual recovery. Never
        // truncate a future version as a side effect of opening the preview.
        if path.exists() {
            let previous = std::fs::symlink_metadata(path)?;
            if !previous.is_file() || previous.len() > Options::MAX_BYTES as u64 {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            let previous = std::fs::read(path)?;
            if Options::decode(&previous).is_none() {
                let backup =
                    path.with_extension(format!("{}-{write}.recovery", std::process::id()));
                std::fs::File::create_new(backup)?.write_all(&previous)?;
            }
        }
        std::fs::rename(&tmp, path)?;
        Ok(true)
    };
    let mut commit = commit;
    let result = commit();
    if !matches!(result, Ok(true)) {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_reopens_recovers_and_resets_without_writing_engine_preferences() {
        let dir = std::env::temp_dir().join(format!("marsa-appearance-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("review.json");
        assert_eq!(read_profile(&file), None);
        std::fs::write(&file, b"{").unwrap();
        assert_eq!(read_profile(&file), None);
        let mut options = Options::default();
        options.language = Language::Arabic;
        options.design = WorkspaceDesign::Tide;
        options.soft_gradient = true;
        options.reverse_gradient = true;
        options.background = Some([19, 68, 111]);
        options.collapsed = true;
        options.show_ports = false;
        write_profile(&file, options, next_write()).unwrap();
        assert_eq!(read_profile(&file), Some((options, false)));
        let older = next_write();
        write_profile(&file, Options::default(), next_write()).unwrap();
        write_profile(&file, options, older).unwrap();
        assert_eq!(read_profile(&file), Some((Options::default(), false)));
        std::fs::remove_file(file).unwrap();
        let copies = std::fs::read_dir(&dir)
            .unwrap()
            .map(|f| f.unwrap().path())
            .collect::<Vec<_>>();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read(&copies[0]).unwrap(), b"{");
        std::fs::remove_file(&copies[0]).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
