//! Stateless examples use the real viewport and the draft preferences. Only the
//! six example services are synthetic. They never subscribe to an engine.
use super::*;
use crate::screens::{
    common::technical,
    containers::{lifecycle_ring, project_meter},
};
use marsa_ui::{
    gpui::{Hsla, img, svg},
    preferences::UiFontSize,
};

#[derive(Clone, Copy)]
pub(super) struct Viewport {
    width: f32,
    height: f32,
    font: UiFontSize,
}

impl Viewport {
    pub(super) fn new(window: &Window, display: DisplaySettings) -> Self {
        let size = window.viewport_size();
        Self {
            width: size.width.into(),
            height: size.height.into(),
            font: display.ui_font_size,
        }
    }

    fn sections(self, o: Options) -> (bool, bool, bool) {
        let style = layout(o.design);
        let collapsed = o.collapsed
            || style.icons_only(
                self.width,
                self.font != UiFontSize::Default,
                Route::WORKSPACE.len() + Route::SYSTEM.len(),
            );
        let large = matches!(self.font, UiFontSize::Large | UiFontSize::ExtraLarge);
        let (summary, tabs) =
            style
                .resolve(&o)
                .sections(o, self.width, self.height, large, false, true);
        (collapsed, summary, tabs)
    }

    /// Keep the same hierarchy as the full sample, even at menu scale.
    pub(super) fn thumbnail(self, o: Options, l: Locale, p: Palette) -> Div {
        let style = layout(o.design);
        let policy = style.resolve(&o);
        let (collapsed, summary, tabs) = self.sections(o);
        let muted = color(p, ColorToken::TextMuted).opacity(0.5);
        let accent = color(p, ColorToken::AccentDefault);
        let good = color(p, ColorToken::StatusRunning);
        let bar = |w, ink: Hsla| div().rounded_full().w(px(w)).h(px(2.5)).bg(ink);
        let rail = if collapsed { 5. } else { 14. };
        let nav = || {
            if style.horizontal {
                row(l).justify_between().w_full()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_between()
                    .w(px(rail))
                    .h_full()
            }
            .child(bar(if collapsed { 4. } else { 11. }, accent))
            .children((0..6).map(|i| {
                bar(
                    if collapsed { 3. } else { 8. },
                    if i == 1 { accent } else { muted },
                )
            }))
            .child(bar(4., muted))
        };
        let command = row(l)
            .gap(px(3.))
            .w_full()
            .when(!style.horizontal, |r| r.child(div().w(px(rail))))
            .child(bar(21., muted))
            .child(div().flex_1())
            .child(bar(5., muted))
            .child(bar(5., muted));
        let page = div()
            .flex()
            .flex_col()
            .justify_between()
            .p(px(4.))
            .flex_1()
            .h_full()
            .rounded(px(page_radius(o.corners) * 0.18))
            .bg(color(p, ColorToken::Workspace))
            .child(
                row(l)
                    .justify_between()
                    .child(bar(16., muted))
                    .child(bar(9., accent)),
            )
            .when(tabs, |el| {
                el.child(
                    row(l)
                        .gap_1()
                        .child(bar(7., accent))
                        .child(bar(6., muted))
                        .child(bar(6., muted)),
                )
            })
            .child(
                row(l)
                    .justify_between()
                    .child(bar(13., muted))
                    .child(bar(4., muted)),
            )
            .children([20., 13., 17., 11.].into_iter().enumerate().map(|(i, w)| {
                let project = i % 2 == 0;
                row(l)
                    .justify_between()
                    .rounded(px(2.))
                    .when(project && policy.tint_projects, |r| {
                        r.bg(color(p, ColorToken::AccentSubtle))
                    })
                    .child(bar(w, muted))
                    .when(project && policy.project_meter && !o.compact, |r| {
                        r.child(bar(10., good))
                    })
                    .when(!project, |r| {
                        r.child(bar(if policy.status_chip { 9. } else { 3. }, good))
                    })
            }));
        let body = row(l)
            .flex_1()
            .min_h_0()
            .gap(px(3.))
            .when(!style.horizontal, |el| el.child(nav()))
            .child(page)
            .when(summary, |el| {
                el.child(
                    div()
                        .w(px(11.))
                        .h_full()
                        .rounded(px(3.))
                        .bg(color(p, ColorToken::BrandInk)),
                )
            });
        div()
            .flex()
            .flex_col()
            .w(px(88.))
            .h(px(58.))
            .flex_shrink_0()
            .p(px(4.))
            .gap(px(3.))
            .rounded(px(8.))
            .bg(background(p, o))
            .border_1()
            .border_color(color(p, ColorToken::BorderSubtle))
            .when(style.horizontal, |el| el.child(nav()))
            .child(command)
            .child(body)
    }

    pub(super) fn sample(self, o: Options, l: Locale, p: Palette, cx: &App) -> Div {
        let style = layout(o.design);
        let policy = style.resolve(&o);
        let (collapsed, summary, tabs) = self.sections(o);
        let short = self.height < 750.;
        let muted = color(p, ColorToken::TextMuted);
        let ink = color(p, ColorToken::TextPrimary);
        let accent = color(p, ColorToken::AccentDefault);
        let surface = color(p, ColorToken::Workspace);
        let horizontal = style.horizontal;
        let rail = if collapsed { 30. } else { 114. };
        let glyph = |path: &'static str| svg().path(path).size(px(12.)).text_color(muted);
        let command = row(l)
            .w_full()
            .gap_2()
            .h(px(24.))
            .flex_shrink_0()
            .when(!horizontal, |r| r.child(div().w(px(rail))))
            .child(
                row(l)
                    .h_full()
                    .gap_1()
                    .px_2()
                    .w(px(158.))
                    .rounded(px(8.))
                    .bg(surface)
                    .text_color(muted)
                    .child(glyph("icons/search.svg"))
                    .child(gui::GUI_DESKTOP_SEARCH_COMMANDS.text(l)),
            )
            .child(div().flex_1())
            .child(glyph("icons/layers.svg"))
            .child(style.name.text(l))
            .child(glyph("icons/palette.svg"))
            .child(gui::GUI_DESKTOP_SETTINGS_APPEARANCE.text(l));
        let nav = if horizontal {
            row(l).w_full().justify_between().h(px(24.))
        } else {
            div()
                .flex()
                .flex_col()
                .justify_between()
                .w(px(rail))
                .when(collapsed, |n| n.items_center())
        };
        let nav = nav
            .flex_shrink_0()
            .child(if collapsed {
                img(marsa_ui::MARSA_MARK).size(px(22.))
            } else {
                img(marsa_ui::workspace_logo(l, p.is_dark()))
                    .w(px(84.))
                    .h(px(84. * 210. / 848.))
            })
            .children(Route::WORKSPACE.iter().chain(&Route::SYSTEM).map(|route| {
                let active = *route == Route::Containers;
                let fg = if active { accent } else { muted };
                row(l)
                    .gap_1()
                    .px(px(4.))
                    .h(px(if short { 16. } else { 20. }))
                    .text_color(fg)
                    .when(active, |el| {
                        el.bg(color(p, ColorToken::AccentSubtle))
                            .rounded(px(7.))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(svg().path(route.icon()).size(px(12.)).text_color(fg))
                    .when(!collapsed && (!horizontal || active), |el| {
                        el.child(route.name(l))
                    })
            }))
            .child(
                row(l)
                    .gap_1()
                    .px(px(4.))
                    .child(glyph("icons/arrow-down-up.svg"))
                    .when(!horizontal && !collapsed, |r| {
                        r.child(gui::GUI_ENVIRONMENT_MANAGE.text(l))
                    }),
            )
            .child(
                row(l)
                    .gap_1()
                    .px(px(4.))
                    .child(glyph(if horizontal {
                        if collapsed {
                            "icons/panel-top-open.svg"
                        } else {
                            "icons/panel-top-close.svg"
                        }
                    } else {
                        "icons/columns-2.svg"
                    }))
                    .when(!horizontal && !collapsed, |r| {
                        r.child(gui::GUI_DESKTOP_COLLAPSE_SIDEBAR.text(l))
                    }),
            );
        let [face, action_ink] = p.workspace_action();
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(
                row(l)
                    .justify_between()
                    .gap_2()
                    .pb_1()
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(Route::Containers.name(l)),
                    )
                    .child(
                        row(l)
                            .gap_1()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .px_3()
                            .py_1()
                            .bg(Hsla::from(face))
                            .text_color(action_ink)
                            .rounded(px(9.))
                            .child(
                                svg()
                                    .path("icons/plus.svg")
                                    .size(px(12.))
                                    .text_color(action_ink),
                            )
                            .child(gui::GUI_DESKTOP_NEW_CONTAINER.text(l)),
                    ),
            )
            .when(tabs, |el| {
                el.child(
                    row(l)
                        .gap_3()
                        .text_size(px(11.))
                        .text_color(muted)
                        .mb_1()
                        .child(
                            div()
                                .pb_1()
                                .border_b_2()
                                .border_color(accent)
                                .text_color(accent)
                                .child(gui::GUI_DESKTOP_ALL.text(l)),
                        )
                        .child(gui::GUI_DESKTOP_RUNNING.text(l))
                        .child(gui::GUI_DESKTOP_PAUSED.text(l)),
                )
            })
            .child(
                row(l)
                    .gap_2()
                    .h(px(23.))
                    .mb_1()
                    .text_color(muted)
                    .child(
                        row(l)
                            .gap_1()
                            .px_2()
                            .h_full()
                            .rounded(px(8.))
                            .bg(color(p, ColorToken::WorkspaceRail))
                            .child(glyph("icons/search.svg"))
                            .child(gui::GUI_DESKTOP_SEARCH_CONTAINERS.text(l)),
                    )
                    .child(glyph("icons/list-filter.svg"))
                    .child(glyph("icons/layers.svg"))
                    .child(div().flex_1())
                    .child(glyph("icons/table.svg"))
                    .child(glyph("icons/sliders-horizontal.svg")),
            )
            .child(
                row(l)
                    .justify_between()
                    .px_1()
                    .h(px(18.))
                    .text_color(muted)
                    .border_b_1()
                    .border_color(color(p, ColorToken::WorkspaceRule))
                    .child(gui::GUI_DESKTOP_NAME.text(l))
                    .child(gui::GUI_DESKTOP_STATE.text(l)),
            )
            .children(
                [
                    ("atlas", ["atlas-api-1", "atlas-cache-1", "atlas-worker-1"]),
                    (
                        "observatory",
                        [
                            "observatory-collector-1",
                            "observatory-grafana-1",
                            "observatory-prometheus-1",
                        ],
                    ),
                ]
                .into_iter()
                .map(|(project, services)| {
                    let [tile, glyph_ink, tint] = p.project_mark(Some(project));
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            row(l)
                                .gap_2()
                                .font_weight(FontWeight::SEMIBOLD)
                                .h(px(if short { 19. } else { 23. }))
                                .px_1()
                                .rounded(px(6.))
                                .when(policy.tint_projects, |el| el.bg(Hsla::from(tint)))
                                .child(
                                    div()
                                        .size(px(14.))
                                        .rounded(px(4.))
                                        .bg(Hsla::from(tile))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            svg()
                                                .path("icons/layers.svg")
                                                .size(px(10.))
                                                .text_color(glyph_ink),
                                        ),
                                )
                                .child(technical(project))
                                .when(policy.project_meter && !o.compact, |el| {
                                    el.child(project_meter(services.len(), 2, p, cx))
                                        .child(technical("2/3"))
                                }),
                        )
                        .children(services.iter().map(|name| {
                            let (state, status, fill) = match *name {
                                "atlas-worker-1" => (
                                    gui::GUI_DESKTOP_PAUSED,
                                    ColorToken::StatusPaused,
                                    ColorToken::StatusPausedBg,
                                ),
                                "observatory-collector-1" => (
                                    gui::GUI_OVERVIEW_RESTARTING,
                                    ColorToken::StatusStarting,
                                    ColorToken::StatusStartingBg,
                                ),
                                _ => (
                                    gui::GUI_DESKTOP_RUNNING,
                                    ColorToken::StatusRunning,
                                    ColorToken::StatusRunningBg,
                                ),
                            };
                            row(l)
                                .gap_2()
                                .justify_between()
                                .px_1()
                                .h(px(if short {
                                    18.
                                } else if o.compact {
                                    21.
                                } else {
                                    26.
                                }))
                                .border_b_1()
                                .border_color(color(p, ColorToken::WorkspaceRule))
                                .child(
                                    align(
                                        div().flex_1().min_w_0().truncate().text_size(px(12.)),
                                        l,
                                    )
                                    .child(technical(name)),
                                )
                                .child(
                                    row(l)
                                        .gap_1()
                                        .text_size(px(12.))
                                        .text_color(color(p, status))
                                        .when(policy.status_chip, |el| {
                                            el.rounded(px(7.)).px_2().bg(color(p, fill))
                                        })
                                        .child(
                                            div().size(px(5.)).rounded_full().bg(color(p, status)),
                                        )
                                        .child(state.text(l)),
                                )
                        }))
                }),
            );
        let body = row(l)
            .items_start()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_2()
            .h_full()
            .p_2()
            .bg(surface)
            .rounded(px(page_radius(o.corners) * 0.55))
            .child(content.h_full())
            .when(summary, |el| el.child(inventory(l, p)));
        let frame = div()
            .flex()
            .flex_col()
            .h(px(if short { 316. } else { 400. }))
            .w_full()
            .rounded(px(18.))
            .overflow_hidden()
            .p(px(8.))
            .gap(px(6.))
            .text_color(ink)
            .text_size(px(11.))
            .line_height(px(15.))
            .bg(background(p, o))
            .children(wave(p, o, 0.5));
        if horizontal {
            frame.child(nav).child(command).child(body)
        } else {
            frame.child(command).child(
                row(l)
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .gap_2()
                    .child(nav.h_full())
                    .child(body),
            )
        }
    }
}

fn inventory(l: Locale, p: Palette) -> Div {
    let dark = p.with_appearance(marsa_ui::tokens::Appearance::Dark);
    div()
        .flex()
        .flex_col()
        .w(px(120.))
        .gap_1()
        .p_1()
        .rounded(px(14.))
        .bg(color(p, ColorToken::WorkspaceRail))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .py_2()
                .items_center()
                .rounded(px(10.))
                .bg(color(dark, ColorToken::BrandInk))
                .text_color(color(dark, ColorToken::TextPrimary))
                .child(gui::GUI_WORKSPACE_INVENTORY.text(l))
                .child(lifecycle_ring([4, 1, 0, 1, 0], l, 86., None)),
        )
        .children(
            [
                (gui::GUI_DESKTOP_ALL, "6"),
                (gui::GUI_DESKTOP_RUNNING, "4"),
                (gui::GUI_DESKTOP_PAUSED, "1"),
                (gui::GUI_OVERVIEW_RESTARTING, "1"),
            ]
            .map(|(key, count)| {
                row(l)
                    .w_full()
                    .px_2()
                    .h(px(22.))
                    .justify_between()
                    .when(key == gui::GUI_DESKTOP_ALL, |r| {
                        r.bg(color(p, ColorToken::Workspace))
                            .text_color(color(p, ColorToken::AccentDefault))
                            .rounded(px(8.))
                    })
                    .child(key.text(l))
                    .child(count)
            }),
        )
}
