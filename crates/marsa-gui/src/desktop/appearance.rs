//! A live, reversible inspector for the opt-in workspace. It edits only the
//! presentation record. Engine settings, credentials and selections stay put.
use super::*;
use crate::screens::common::{align, resource_input};
use marsa_ui::{
    direction::{self, LogicalStyle as _},
    gpui::{Div, FontWeight, linear_color_stop, linear_gradient},
    gpui_component::{Disableable as _, Selectable as _, input::InputEvent},
    preferences::{BackgroundStyle, WorkspaceDesign, WorkspacePreferences as Options},
    tokens::{typography::ui_size, workspace::Density},
};

pub(super) struct Editor {
    original: Options,
    pub(super) inputs: [Entity<InputState>; 2],
    _subscriptions: [Subscription; 2],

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
            if options.design == WorkspaceDesign::Tide {
                106.
            } else {
                164.
            },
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
    (o.design == WorkspaceDesign::Tide && o.style == BackgroundStyle::Gradient).then(|| {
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
    fn current_options(&self, cx: &App) -> Options {
        let mut options = self.options;
        options.collapsed = self.collapsed;
        options.compact = workspace::density(cx) == Density::Compact;
        options.accent = self.accent;
        options.theme = self.appearance_preference;
        options.language = if self.locale == Locale::Arabic {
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
                        next.background = parsed;
                        if parsed.is_some() && next.style == BackgroundStyle::Solid {
                            next.style = BackgroundStyle::Tint;
                        }
                    }
                    this.apply_options(next, window, cx);
                },
            )
        });
        self.editor = Some(Editor {
            original,
            inputs,
            _subscriptions: subscriptions,

            previous: window.focused(cx).map(|h| h.downgrade()),
            saving: false,
            error: false,
        });
        self.focus.focus(window, cx);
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
                let job = cx
                    .background_executor()
                    .spawn(async move { write_profile(&path, options).is_ok() });
                cx.spawn_in(window, async move |this, cx| {
                    let saved = job.await;
                    let _ = this.update_in(cx, |this, window, cx| {
                        if let Some(edit) = &mut this.editor {
                            edit.saving = false;
                            edit.error = !saved;
                        }
                        if saved {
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

    pub(super) fn appearance_panel(&self, cx: &mut Context<Self>) -> Option<Div> {
        let edit = self.editor.as_ref()?;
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
        let choice = |key: marsa_ui::TextKey, active: bool, next: Options| {
            let label = key.text(l);
            Button::new(label)
                .ghost()
                .h(px(32.))
                .px_2()
                .selected(active)
                .toggled(active)
                .label(label)
                .accessibility_label(label)
                .disabled(edit.saving)
                .when(active, |b| {
                    b.icon(IconName::Check)
                        .bg(color(p, ColorToken::AccentSubtle))
                        .text_color(color(p, ColorToken::AccentDefault))
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(e) = &this.editor {
                        for (field, value) in
                            e.inputs.iter().zip([next.custom_accent, next.background])
                        {
                            let v = hex(value);
                            if field.read(cx).value().as_ref() != v {
                                field.update(cx, |state, cx| state.set_value(v, window, cx));
                            }
                        }
                    }
                    this.apply_options(next, window, cx);
                }))
        };
        let mut themes = line();
        for (label, theme) in [
            (gui::GUI_DESKTOP_SYSTEM, Theme::System),
            (gui::GUI_DESKTOP_LIGHT, Theme::Light),
            (gui::GUI_DESKTOP_DARK, Theme::Dark),
        ] {
            let mut next = o;
            next.theme = theme;
            themes = themes.child(choice(label, o.theme == theme, next));
        }
        // Reserve space for the checkmark so toggling one choice never moves
        // the next pointer target. Match the two-column preset grid.
        let pair_width = px(148.);
        let mut presets = line();
        for (label, accent) in [
            (gui::GUI_WORKSPACE_DEFAULT, AccentColor::Coral),
            (gui::GUI_ACCENT_OCEAN, AccentColor::Ocean),
            (gui::GUI_ACCENT_FERN, AccentColor::Fern),
            (gui::GUI_ACCENT_VIOLET, AccentColor::Violet),
        ] {
            let mut next = o;
            next.accent = accent;
            next.custom_accent = None;
            next.background = None;
            next.style = BackgroundStyle::Gradient;
            presets = presets.child(
                choice(
                    label,
                    o.accent == accent && o.custom_accent.is_none() && o.background.is_none(),
                    next,
                )
                .w(pair_width)
                .child(
                    div()
                        .size(px(10.))
                        .rounded_full()
                        .bg(color(p.with_accent(accent), ColorToken::AccentDefault)),
                ),
            );
        }
        let designs = [
            (gui::GUI_WORKSPACE_LAGOON, WorkspaceDesign::Lagoon),
            (gui::GUI_WORKSPACE_STUDIO, WorkspaceDesign::Studio),
            (gui::GUI_WORKSPACE_TIDE, WorkspaceDesign::Tide),
        ]
        .into_iter()
        .fold(line(), |buttons, (key, design)| {
            let mut next = o;
            next.design = design;
            if design != o.design {
                next.collapsed = design == WorkspaceDesign::Lagoon;
            }
            buttons.child(choice(key, o.design == design, next))
        });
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
        let mut alt = o;
        alt.language = if l == Locale::Arabic {
            Language::English
        } else {
            Language::Arabic
        };
        let mut reset = Options::default();
        reset.language = o.language;
        reset.collapsed = true;
        let mut density = o;
        density.compact = !o.compact;
        let mut rail = o;
        rail.collapsed = !o.collapsed;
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
                    .child(choice(
                        if l == Locale::Arabic {
                            gui::GUI_LANGUAGE_ENGLISH_US_AUTONYM
                        } else {
                            gui::GUI_LANGUAGE_ARABIC_AUTONYM
                        },
                        false,
                        alt,
                    )),
            )
            .child(title(gui::GUI_WORKSPACE_DESIGN))
            .child(designs)
            .child(themes)
            .child(title(gui::GUI_WORKSPACE_PRESETS))
            .child(presets)
            .child(line().children(fields))
            .child(if invalid {
                note(gui::GUI_WORKSPACE_INVALID).text_color(color(p, ColorToken::StatusError))
            } else {
                note(gui::GUI_WORKSPACE_ADJUSTED)
            })
            .child(styles)
            .when(o.style == BackgroundStyle::Gradient, |el| {
                el.child(
                    line()
                        .child(
                            choice(gui::GUI_WORKSPACE_REVERSE, o.reverse_gradient, reverse)
                                .w(pair_width),
                        )
                        .child(
                            choice(gui::GUI_WORKSPACE_SOFTEN, o.soft_gradient, softer)
                                .w(pair_width),
                        ),
                )
            })
            .child(title(gui::GUI_WORKSPACE_DENSITY))
            .child(
                line()
                    .child(choice(
                        gui::GUI_WORKSPACE_COMFORTABLE,
                        !o.compact,
                        if o.compact { density } else { o },
                    ))
                    .child(choice(
                        gui::GUI_WORKSPACE_COMPACT,
                        o.compact,
                        if o.compact { o } else { density },
                    )),
            )
            .child(
                line()
                    .justify_between()
                    .child(title(if o.design == WorkspaceDesign::Tide {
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
            .child(title(gui::GUI_WORKSPACE_COLUMNS))
            .child(columns)
            .child(note(gui::GUI_WORKSPACE_BREAKPOINT))
            .children(edit.error.then(|| {
                note(gui::GUI_WORKSPACE_SAVE_ERROR).text_color(color(p, ColorToken::StatusError))
            }));
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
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
                        .child(choice(gui::GUI_DESKTOP_RESET_COLUMNS, false, reset)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(content),
                )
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
pub(super) fn load_profile() -> Option<Options> {
    read_profile(&profile_path()?)
}

#[cfg(any(test, feature = "qualification"))]
fn read_profile(path: &std::path::Path) -> Option<Options> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(4097)
        .read_to_end(&mut bytes)
        .ok()?;
    Options::decode(&bytes)
}

fn write_profile(path: &std::path::Path, options: Options) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::File::create_new(&tmp)?;
    file.write_all(&options.encode()?)?;
    std::fs::rename(tmp, path)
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
        write_profile(&file, options).unwrap();
        assert_eq!(read_profile(&file), Some(options));
        write_profile(&file, Options::default()).unwrap();
        assert_eq!(read_profile(&file), Some(Options::default()));
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
