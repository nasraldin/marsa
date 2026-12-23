//! Shared choices for onboarding, the style picker and the Appearance inspector.
//! All three edit the same draft and keep the same keyboard and selection behavior.
use super::*;
use marsa_ui::{TextKey, gpui::svg};

impl Desktop {
    pub(super) fn segments(
        &self,
        options: impl IntoIterator<Item = (TextKey, bool, Options)>,
        cx: &Context<Self>,
    ) -> Div {
        let (l, p) = (self.locale, self.palette);
        row(l)
            .w_full()
            .p_1()
            .gap_1()
            .rounded(px(14.))
            .bg(color(p, ColorToken::WorkspaceRail))
            .children(options.into_iter().map(|(key, active, next)| {
                self.option_control(key, Some(active), next, cx)
                    .when(key == gui::GUI_STYLE_COMFORTABLE, |b| {
                        b.accessibility_label(gui::GUI_WORKSPACE_COMFORTABLE.text(l))
                    })
                    .when(key == gui::GUI_STYLE_COMPACT, |b| {
                        b.accessibility_label(gui::GUI_WORKSPACE_COMPACT.text(l))
                    })
                    .flex_1()
                    .min_w_0()
                    .h(px(32.))
                    .px_1()
                    .rounded(px(10.))
                    .when(active, |b| {
                        b.bg(color(p, ColorToken::Workspace))
                            .border_1()
                            .border_color(color(p, ColorToken::AccentDefault))
                    })
                    .child(
                        div()
                            .text_size(ui_size(13.))
                            .when(active, |d| {
                                d.font_weight(FontWeight::SEMIBOLD)
                                    .text_color(color(p, ColorToken::AccentDefault))
                            })
                            .child(key.text(l)),
                    )
            }))
    }

    fn illustrated_choice(
        &self,
        key: TextKey,
        active: bool,
        next: Options,
        illustration: impl IntoElement,
        cx: &Context<Self>,
    ) -> Button {
        let p = self.palette;
        let accent = color(p, ColorToken::AccentDefault);
        self.option_control(key, Some(active), next, cx)
            .flex_1()
            .min_w_0()
            .h(px(60.))
            .rounded(px(14.))
            .p_0()
            .border_1()
            .border_color(if active {
                accent
            } else {
                color(p, ColorToken::BorderSubtle)
            })
            .when(active, |b| b.bg(color(p, ColorToken::AccentSubtle)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .text_size(ui_size(13.))
                    .when(active, |d| {
                        d.text_color(accent).font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(illustration)
                    .child(key.text(self.locale)),
            )
    }

    pub(super) fn theme_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        row(self.locale)
            .w_full()
            .gap_2()
            .children(THEMES.map(|(key, theme)| {
                let active = theme == o.theme;
                let icon = match theme {
                    Theme::Light => "icons/sun.svg",
                    Theme::Dark => "icons/moon.svg",
                    Theme::System => "icons/monitor.svg",
                };
                let mut next = o;
                next.theme = theme;
                let glyph = svg().path(icon).size(px(18.)).text_color(color(
                    self.palette,
                    if active {
                        ColorToken::AccentDefault
                    } else {
                        ColorToken::TextMuted
                    },
                ));
                self.illustrated_choice(key, active, next, glyph, cx)
            }))
    }

    pub(super) fn corner_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        let choices = [
            (gui::GUI_WORKSPACE_CORNERS_SUBTLE, PageCorners::Subtle),
            (gui::GUI_WORKSPACE_CORNERS_BALANCED, PageCorners::Balanced),
            (gui::GUI_WORKSPACE_CORNERS_SOFT, PageCorners::Soft),
        ];
        row(self.locale)
            .w_full()
            .gap_2()
            .children(choices.map(|(key, corners)| {
                let mut next = o;
                next.corners = corners;
                let active = corners == o.corners;
                let shape = div()
                    .w(px(32.))
                    .h(px(20.))
                    .rounded(px(page_radius(corners) * 0.25))
                    .border_2()
                    .border_color(color(
                        self.palette,
                        if active {
                            ColorToken::AccentDefault
                        } else {
                            ColorToken::TextMuted
                        },
                    ));
                self.illustrated_choice(key, active, next, shape, cx)
            }))
    }

    pub(super) fn preset_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        let (l, p) = (self.locale, self.palette);
        row(l)
            .w_full()
            .gap_1()
            .children(PRESETS.map(|(key, preset)| {
                let active = o.accent == preset && o.custom_accent.is_none();
                let mut next = o;
                next.accent = preset;
                next.custom_accent = None;
                let swatch = p.with_accent(preset);
                self.option_control(key, Some(active), next, cx)
                    .flex_1()
                    .min_w_0()
                    .h(px(60.))
                    .rounded(px(14.))
                    .p_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .text_size(ui_size(13.))
                            .when(active, |el| el.font_weight(FontWeight::SEMIBOLD))
                            .child(
                                div()
                                    .size(px(28.))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(color(swatch, ColorToken::AccentDefault))
                                    .children(active.then(|| {
                                        svg()
                                            .path("icons/check.svg")
                                            .size(px(17.))
                                            .text_color(color(swatch, ColorToken::TextOnAccent))
                                    })),
                            )
                            .child(key.text(l)),
                    )
            }))
    }

    pub(super) fn density_choices(&self, o: Options, cx: &Context<Self>) -> Div {
        self.segments(
            [
                (gui::GUI_STYLE_COMFORTABLE, false),
                (gui::GUI_STYLE_COMPACT, true),
            ]
            .map(|(key, compact)| {
                let mut next = o;
                next.compact = compact;
                (key, o.compact == compact, next)
            }),
            cx,
        )
    }
}
