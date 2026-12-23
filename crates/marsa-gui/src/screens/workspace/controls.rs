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
        button::{Button, ButtonVariants},
        input::Input,
    },
    tokens::{scale::Motion, typography::ui_size},
};

pub(crate) const ACTION: f32 = 40.;
pub(crate) const FIELD: f32 = 36.;
const CORNER: f32 = 14.;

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
