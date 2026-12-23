//! Geometry and roles shared by the preview's window, editor and resource controls.
//! Keep action targets independent of row density and the active workspace.
use super::color;
use marsa_ui::{
    ColorToken, Palette,
    gpui::{
        Animation, AnimationExt, AnyElement, ElementId, FontWeight, IntoElement, Styled,
        ease_out_quint, px,
    },
    gpui_component::{
        Icon,
        button::{Button, ButtonVariants},
        input::Input,
    },
    tokens::{scale::Motion, typography::ui_size},
};

pub(crate) const ACTION: f32 = 40.;
pub(crate) const FIELD: f32 = 36.;
pub(crate) use marsa_ui::tokens::workspace::CONTROL_RADIUS as CORNER;

/// A single visual vocabulary for labelled actions. The caller chooses the
/// intent, independently of button IDs, translations, colour and emphasis.
/// Segments, tabs and value choices stay text-only unless they show a state.
#[derive(Clone, Copy)]
pub(crate) enum ActionIcon {
    Add,
    Close,
    Confirm,
    Save,
    Edit,
    Restore,
    ResetFilter,
    Refresh,
    Browse,
    Manage,
    Copy,
    Inspect,
    Clean,
    Test,
    Install,
    Scan,
    Download,
    Remove,
    Run,
    Stop,
    Upload,
    Attach,
    Detach,
    Deploy,
    Tag,
    Back,
    Next,
}

impl ActionIcon {
    pub(crate) fn button(self, id: impl Into<ElementId>) -> Button {
        let path = match self {
            Self::Add => "icons/plus.svg",
            Self::Close => "icons/x.svg",
            Self::Confirm => "icons/check.svg",
            Self::Save => "icons/save.svg",
            Self::Edit => "icons/pencil.svg",
            Self::Restore => "icons/rotate-ccw.svg",
            Self::ResetFilter => "icons/funnel-x.svg",
            Self::Refresh => "icons/refresh-cw.svg",
            Self::Browse => "icons/folder-open.svg",
            Self::Manage => "icons/settings-2.svg",
            Self::Copy => "icons/copy.svg",
            Self::Inspect => "icons/eye.svg",
            Self::Clean => "icons/brush-cleaning.svg",
            Self::Test => "icons/network.svg",
            Self::Install => "icons/package-check.svg",
            Self::Scan => "icons/scan-line.svg",
            Self::Download => "icons/download.svg",
            Self::Remove => "icons/trash.svg",
            Self::Run => "icons/play.svg",
            Self::Stop => "icons/square.svg",
            Self::Upload => "icons/upload.svg",
            Self::Attach => "icons/link.svg",
            Self::Detach => "icons/unlink.svg",
            Self::Deploy => "icons/file.svg",
            Self::Tag => "icons/tag.svg",
            Self::Back => marsa_ui::direction::BACK_ICON,
            Self::Next => marsa_ui::direction::NEXT_ICON,
        };
        with_icon(Button::new(id), path)
    }
}

/// Keep the visible action label and the accessible name in sync. Component
/// icons inherit the button's foreground, including disabled and hover states.
pub(crate) fn with_icon(button: Button, path: &'static str) -> Button {
    if super::PREVIEW {
        button.icon(Icon::default().path(path).size(px(16.)))
    } else {
        button
    }
}

/// A single hit region for commands, independent of the glyph, direction,
/// density and button variant. Keep the name available on hover and to AX.
pub(crate) fn icon_action(
    button: Button,
    label: impl Into<marsa_ui::gpui::SharedString>,
) -> Button {
    let label = label.into();
    square(button)
        .accessibility_label(label.clone())
        .tooltip(label)
}

pub(crate) fn square(button: Button) -> Button {
    button
        .size(px(ACTION))
        .flex_shrink_0()
        .p_0()
        .rounded(px(CORNER))
}

pub(crate) fn action(button: Button) -> Button {
    button
        .h(px(ACTION))
        .rounded(px(CORNER))
        .px_4()
        .text_size(ui_size(14.))
        .font_weight(FontWeight::MEDIUM)
}

pub(crate) fn primary(button: Button) -> Button {
    action(button.primary())
}

pub(crate) fn secondary(button: Button) -> Button {
    action(button.secondary())
}

pub(crate) fn tool(button: Button) -> Button {
    button
        .ghost()
        .h(px(FIELD))
        .rounded(px(CORNER))
        .px_2()
        .text_size(ui_size(14.))
}

pub(crate) fn field(input: Input, palette: Palette) -> Input {
    input
        .h(px(FIELD))
        .rounded(px(CORNER))
        .bg(color(palette, ColorToken::WorkspaceRail))
        .border_color(color(palette, ColorToken::BorderControl))
        .text_size(ui_size(14.))
}

// Keep the final layout and focus targets in place while a panel appears.
// GPUI resolves this one-shot at its end state when Reduce Motion is active.
pub(crate) fn reveal<T: IntoElement + Styled + 'static>(
    element: T,
    id: impl Into<ElementId>,
) -> AnyElement {
    element
        .with_animation(
            id,
            Animation::new(Motion::Normal.duration(false)).with_easing(ease_out_quint()),
            |view, t| view.opacity(0.52 + t * 0.48),
        )
        .into_any_element()
}
