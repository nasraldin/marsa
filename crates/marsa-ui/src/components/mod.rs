//! Token-themed controls for the workspace and its component gallery.

pub mod dialogs;
pub mod feedback;
pub mod indicators;
pub mod inputs;
pub mod manta;
pub mod split;

pub use gpui_component::{
    VirtualList, VirtualListScrollHandle, button, checkbox, dialog, list, menu, notification,
    progress, select, switch, tab, table, tooltip, tree, v_virtual_list,
};

use crate::{ColorToken, Palette};

fn color(palette: Palette, token: ColorToken) -> gpui::Hsla {
    palette.color(token).into()
}

/// Route a screen reader press through the dropdown's keyboard action, even
/// when the pointer is outside the button. The caller tracks the same focus.
pub fn menu_trigger(button: button::Button, focus: &gpui::FocusHandle) -> button::Button {
    use gpui::{InteractiveElement, StatefulInteractiveElement};
    use gpui_base::actions::Confirm;

    // Component buttons already have a stable ID. Expose GPUI's stateful
    // accessibility handler on that node without adding another focus stop.
    struct Trigger(button::Button);
    impl InteractiveElement for Trigger {
        fn interactivity(&mut self) -> &mut gpui::Interactivity {
            self.0.interactivity()
        }
    }
    impl StatefulInteractiveElement for Trigger {}

    let focus = focus.clone();
    Trigger(button)
        .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
            focus.dispatch_action(&Confirm { secondary: false }, window, cx);
        })
        .0
}
