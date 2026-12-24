//! A live, reversible inspector for the opt-in workspace. It edits only the
//! presentation record. Engine settings, credentials and selections stay put.
mod choices;
mod inspector;
mod preview;
mod selector;
pub(super) use selector::selection_mark;

use super::*;
use crate::screens::common::{align, resource_input};
#[cfg(test)]
use marsa_ui::preferences::WorkspaceDesign;
use marsa_ui::{
    direction::{self, LogicalStyle as _},
    gpui::{Div, FontWeight, linear_color_stop, linear_gradient},
    gpui_component::{Disableable as _, Selectable as _, input::InputEvent},
    preferences::{BackgroundStyle, PageCorners, WorkspacePreferences as Options},
    tokens::{
        typography::ui_size,
        workspace::{Density, page_radius},
    },
};
use workspace::{controls, layouts::layout};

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
    pub(super) show_layout: bool,
    pub(super) show_overview: bool,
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
pub(super) fn wave(p: Palette, o: Options, scale: f32) -> Option<impl IntoElement> {
    use gpui::{PathBuilder, canvas, point};
    (layout(o.design).wave && o.style == BackgroundStyle::Gradient).then(|| {
        canvas(
            |_, _, _| (),
            move |area, _, window, _| {
                let pt = |x: f32, y: f32| {
                    point(
                        area.origin.x + area.size.width * x,
                        area.origin.y + px(y * scale),
                    )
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
        .h(px(160. * scale))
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

    pub(super) fn edit_overview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_appearance(window, cx);
        if let Some(e) = &mut self.editor {
            e.show_overview = true;
        }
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
            show_layout: false,
            show_overview: false,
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
    fn option_control(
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
            .accessibility_label(label)
            .disabled(self.editor_saving())
            .when_some(active, |button, on| button.toggled(on))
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

    fn option_button(&self, key: marsa_ui::TextKey, next: Options, cx: &Context<Self>) -> Button {
        let icon = if key == gui::GUI_STYLE_PREVIOUS {
            "icons/undo-2.svg"
        } else if key == gui::GUI_STYLE_RESET_ALL || key == gui::GUI_STYLE_DEFAULTS {
            "icons/rotate-ccw.svg"
        } else {
            "icons/languages.svg"
        };
        controls::with_icon(
            controls::tool(self.option_control(key, None, next, cx)),
            icon,
        )
        .label(key.text(self.locale))
    }

    fn language_button(&self, mut next: Options, cx: &Context<Self>) -> Button {
        let label = if self.locale == Locale::Arabic {
            next.language = Language::English;
            gui::GUI_LANGUAGE_ENGLISH_US_AUTONYM
        } else {
            next.language = Language::Arabic;
            gui::GUI_LANGUAGE_ARABIC_AUTONYM
        };
        self.option_button(label, next, cx).secondary().px_3()
    }
}

fn profile_path() -> Option<std::path::PathBuf> {
    if !PREVIEW
        || !cfg!(feature = "qualification")
        || !matches!(
            std::env::var("MARSA_REVIEW").as_deref(),
            Ok("interactive" | "live")
        )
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
