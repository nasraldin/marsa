//! Page contributions to the single Desktop shell. The route supplies only
//! identity and actions. List state and its subscription stay with the page.
pub(crate) mod controls;
pub(crate) mod layouts;
use super::common::{ScreenContext, color, row};
use marsa_ui::{
    ColorToken,
    gpui::{
        App, ClickEvent, Div, Global, InteractiveElement as _, ParentElement as _,
        StatefulInteractiveElement as _, Styled as _, div, px,
    },
    tokens::{typography::Role, workspace::Density},
};

use marsa_ui::preferences::WorkspacePreferences;
#[derive(Default)]
struct ViewColumns(WorkspacePreferences, bool, layouts::PagePolicy);
impl Global for ViewColumns {}
pub(crate) fn set_columns(options: WorkspacePreferences, cx: &mut App) {
    let docked = cx.try_global::<ViewColumns>().is_some_and(|c| c.1);
    cx.set_global(ViewColumns(
        options,
        docked,
        layouts::layout(options.design).resolve(&options),
    ));
}
pub(crate) fn set_docked(docked: bool, cx: &mut App) {
    if cx.try_global::<ViewColumns>().is_some_and(|c| c.1) != docked {
        cx.default_global::<ViewColumns>().1 = docked;
    }
}
pub(crate) fn columns(cx: &App) -> (WorkspacePreferences, bool) {
    cx.try_global::<ViewColumns>()
        .map(|c| (c.0, c.1))
        .unwrap_or_default()
}

pub(crate) fn policy(cx: &App) -> layouts::PagePolicy {
    cx.try_global::<ViewColumns>()
        .map(|c| c.2)
        .unwrap_or_default()
}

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
    let title = screen
        .typography(Role::Section)
        .apply(div())
        .text_size(marsa_ui::tokens::typography::ui_size(28.))
        .line_height(px(40.))
        .child(title);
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
                        .rounded_full()
                        .px_2()
                        .py_1()
                        .bg(color(screen.palette, ColorToken::WorkspaceRail))
                        .text_color(color(screen.palette, ColorToken::TextMuted))
                        .child(value.to_string())
                })),
        )
        .child(actions)
}
