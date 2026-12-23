//! Aggregate once alongside project health. The vertical legend and horizontal
//! tabs share filter predicates, labels and commands with the detailed menu.
use super::*;
use marsa_ui::gpui::{PathBuilder, canvas, point};

const STATES: [StatusFilter; 5] = [
    StatusFilter::Running,
    StatusFilter::Paused,
    StatusFilter::Stopped,
    StatusFilter::Restarting,
    StatusFilter::Other,
];

#[derive(Clone, Copy, Default)]
pub(super) struct Totals {
    pub(super) states: [usize; 5],
    pub(super) unhealthy: usize,
}
impl Totals {
    pub(super) fn add(&mut self, item: &ContainerSummary) {
        if let Some(index) = STATES.iter().position(|s| s.accepts(item)) {
            self.states[index] += 1;
        }
        self.unhealthy += usize::from(item.health() == Some("unhealthy"));
    }

    pub(super) fn merge(&mut self, other: Self) {
        for (count, n) in self.states.iter_mut().zip(other.states) {
            *count += n;
        }
        self.unhealthy += other.unhealthy;
    }

    pub(super) fn total(self) -> usize {
        self.states.iter().sum()
    }

    pub(super) fn running(self) -> usize {
        self.states[0]
    }

    fn ring(self, total: usize, locale: Locale, diameter: f32, inline: Option<Palette>) -> Div {
        let scale = diameter / 150.;
        let paint = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let center = bounds.center();
                let mut angle = -std::f32::consts::FRAC_PI_2;
                for (index, count) in self.states.into_iter().enumerate() {
                    if count == 0 {
                        continue;
                    }
                    let span = std::f32::consts::TAU * count as f32 / total as f32;
                    let gap = if count == total {
                        0.
                    } else {
                        0.052_f32.min(span * 0.25)
                    };
                    let steps = (span * 24.).ceil() as usize;
                    let mut path = PathBuilder::stroke(px(13. * scale));
                    for step in 0..=steps {
                        let theta = angle + gap / 2. + (span - gap) * step as f32 / steps as f32;
                        let pt = point(
                            center.x + px(64. * scale * theta.cos()),
                            center.y + px(64. * scale * theta.sin()),
                        );
                        if step == 0 {
                            path.move_to(pt);
                        } else {
                            path.line_to(pt);
                        }
                    }
                    if let Ok(path) = path.build() {
                        let arc = inline.map_or_else(
                            || Hsla::from(Palette::lifecycle_arc(index)),
                            |p| color(p, STATES[index].icon().1),
                        );
                        window.paint_path(path, arc);
                    }
                    angle += span;
                }
            },
        );
        div()
            .relative()
            .size(px(diameter))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(paint.absolute().size_full())
            .child(
                div()
                    .text_size(ui_size(28. * scale))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(px(42. * scale))
                    .child(if total > 0 && (inline.is_some() || total >= 100) {
                        format!("{:.0}%", 100. * self.states[0] as f64 / total as f64)
                    } else {
                        isolate_technical_text(&format!("{}/{}", self.states[0], total)).to_string()
                    }),
            )
            .child(
                div()
                    .text_size(ui_size((13. * scale).max(11.)))
                    .child(gui::GUI_DESKTOP_RUNNING.text(locale)),
            )
    }

    pub(super) fn controls(
        self,
        view: &ContainerView,
        vertical: bool,
        cx: &Context<ContainerView>,
    ) -> Div {
        let screen = view.screen();
        let (locale, p) = (screen.locale, screen.palette);
        let total = self.total();
        let ink = p.with_appearance(marsa_ui::tokens::Appearance::Dark);
        let mut block = if vertical {
            div()
                .w(px(230.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .rounded(px(24.))
                .bg(color(p, ColorToken::WorkspaceRail))
                .p_3()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .py_5()
                        .rounded(px(20.))
                        .bg(color(ink, ColorToken::BrandInk))
                        .text_color(color(ink, ColorToken::TextPrimary))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_size(ui_size(15.))
                                .child(gui::GUI_WORKSPACE_INVENTORY.text(locale)),
                        )
                        .child(self.ring(total, locale, 150., None)),
                )
        } else {
            row(cx)
                .gap_2()
                .border_b_1()
                .border_color(color(p, ColorToken::WorkspaceRule))
        };
        let controls = std::iter::once((StatusFilter::All, total))
            .chain(STATES.into_iter().zip(self.states))
            .chain([(StatusFilter::Unhealthy, self.unhealthy)]);
        for (index, (filter, count)) in controls.enumerate() {
            if count == 0 && filter != StatusFilter::All && filter != view.filter {
                continue;
            }
            let active = filter == view.filter;
            let warning = filter == StatusFilter::Unhealthy;
            let label = if vertical && warning {
                gui::GUI_WORKSPACE_WATCH.text(locale)
            } else {
                filter.label(locale)
            };
            let fg = color(
                p,
                if warning {
                    ColorToken::StatusError
                } else if active {
                    ColorToken::AccentDefault
                } else {
                    ColorToken::TextPrimary
                },
            );
            let button = Button::new(("engine-filter", index))
                .toggled(active)
                .ghost()
                .h(px(if vertical { 48. } else { 36. }))
                .px_2()
                .when(vertical, |b| {
                    b.w_full()
                        .rounded(px(14.))
                        .when(active, |b| b.bg(color(p, ColorToken::Workspace)))
                        .when(warning, |b| b.bg(color(p, ColorToken::StatusErrorBg)))
                })
                .accessibility_label(format!("{label} {count}"))
                .child(
                    row(cx)
                        .items_center()
                        .gap_2()
                        .text_color(fg)
                        .text_size(ui_size(14.))
                        .when(vertical, |r| {
                            r.w_full().child(
                                Icon::default()
                                    .path(filter.icon().0)
                                    .size(px(16.))
                                    .text_color(color(p, filter.icon().1)),
                            )
                        })
                        .child(label)
                        .when(vertical, |r| r.child(div().flex_1()))
                        .child(
                            div()
                                .rounded(px(9.))
                                .px_2()
                                .bg(color(
                                    p,
                                    if active {
                                        ColorToken::AccentSubtle
                                    } else {
                                        ColorToken::WorkspaceRail
                                    },
                                ))
                                .child(count.to_string()),
                        ),
                )
                .on_click(cx.listener(move |view, _, _, cx| view.set_status_filter(filter, cx)));
            block = block.child(
                div()
                    .when(!vertical && active, |el| el.border_b_2().border_color(fg))
                    .when(vertical && warning, |el| {
                        el.rounded(px(14.)).bg(color(p, ColorToken::StatusErrorBg))
                    })
                    .child(button),
            );
        }
        block
    }
}

/// The style sample uses the ink surface. An inline summary instead
/// matches the lifecycle colours of its filters on the current surface.
pub(crate) fn lifecycle_ring(
    states: [usize; 5],
    locale: Locale,
    diameter: f32,
    inline: Option<Palette>,
) -> Div {
    let totals = Totals {
        states,
        unhealthy: 0,
    };
    totals.ring(totals.total(), locale, diameter, inline)
}
