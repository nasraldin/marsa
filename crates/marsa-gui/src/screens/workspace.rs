//! Page contributions to the single Desktop shell. The route supplies only
//! identity and actions. List state and its subscription stay with the page.
use super::common::{ScreenContext, color, row};
use marsa_ui::{
    ColorToken,
    gpui::{
        App, ClickEvent, Div, Global, InteractiveElement as _, ParentElement as _,
        StatefulInteractiveElement as _, Styled as _, div, px,
    },
    tokens::{typography::Role, workspace::Density},
};

pub(crate) const PREVIEW: bool = cfg!(feature = "design-preview");

#[derive(Default)]
struct Spacing(Density);
impl Global for Spacing {}

pub(crate) fn density(cx: &App) -> Density {
    cx.try_global::<Spacing>().map(|s| s.0).unwrap_or_default()
}

pub(crate) fn set_density(value: Density, cx: &mut App) {
    cx.set_global(Spacing(value));
    cx.refresh_windows();
}

pub(crate) fn page_header(
    screen: &ScreenContext<'_>,
    title: &'static str,
    count: Option<usize>,
    actions: Div,
) -> Div {
    let title = screen.typography(Role::Section).apply(div()).child(title);
    row(screen.locale)
        .w_full()
        .flex_shrink_0()
        .items_center()
        .gap_3()
        .h(px(48.))
        .child(
            row(screen.locale)
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .gap_3()
                .id("workspace-title")
                .on_click(|event, window, _| {
                    if let ClickEvent::Mouse(mouse) = event
                        && mouse.up.click_count == 2
                    {
                        window.titlebar_double_click();
                    }
                })
                .child(title)
                .children(count.map(|value| {
                    screen
                        .typography(Role::Label)
                        .apply(div())
                        .text_color(color(screen.palette, ColorToken::TextMuted))
                        .child(value.to_string())
                })),
        )
        .child(actions)
}
