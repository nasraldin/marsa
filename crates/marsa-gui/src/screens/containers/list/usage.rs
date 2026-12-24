//! The ten-service qualification dataset is the only source of example
//! metrics. Ordinary summaries have no utilization data. A missing sample
//! must never appear as measured zero or start a background worker.
use super::*;

#[derive(Clone, Copy)]
struct Sample {
    cpu: u16,
    memory_mib: u16,
}

fn sample(entry: &ContainerSummary) -> Option<Sample> {
    if !cfg!(all(feature = "qualification", feature = "design-preview"))
        || !matches!(entry.state(), "running" | "paused")
    {
        return None;
    }
    let index = sample_index(&entry.id)?;
    let (cpu, memory_mib) = [
        (18, 132),
        (4, 74),
        (31, 246),
        (0, 54),
        (9, 125),
        (82, 428),
        (22, 162),
        (6, 46),
        (12, 132),
        (3, 62),
    ][index as usize];
    Some(Sample { cpu, memory_mib })
}

// Match the exact synthetic IDs in tests/native_desktop.rs.
fn sample_index(id: &ContainerId) -> Option<u32> {
    let id = id.as_str();
    let index = u32::from_str_radix(id.get(..8)?, 16)
        .ok()?
        .checked_sub(0xa238bf10)?;
    (index < 10 && u32::from_str_radix(&id[8..], 16) == Ok(index)).then_some(index)
}

pub(super) fn column(entry: &ContainerSummary, palette: Palette, cx: &App) -> Div {
    let mut cell = row(cx)
        .w(px(128.))
        .flex_shrink_0()
        .gap_2()
        .text_size(ui_size(12.));
    if let Some(value) = sample(entry) {
        cell = cell
            .child(
                div()
                    .text_color(color(palette, ColorToken::ChartCpu))
                    .child(isolate_technical_text(&format!("{}%", value.cpu))),
            )
            .child(
                div()
                    .text_color(color(palette, ColorToken::ChartMemory))
                    .child(isolate_technical_text(&format!("{} MiB", value.memory_mib))),
            );
    } else {
        cell = cell.child("—");
    }
    cell
}

pub(super) fn meters(entry: &ContainerSummary, palette: Palette, locale: Locale, cx: &App) -> Div {
    let Some(usage) = sample(entry) else {
        return row(cx)
            .items_center()
            .h(px(26.))
            .text_size(ui_size(12.))
            .text_color(color(palette, ColorToken::TextMuted))
            .child(gui::GUI_RESOURCE_UNAVAILABLE.text(locale));
    };
    let meter = |title: marsa_ui::TextKey, token, text: String, fraction: f32| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                row(cx)
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_color(color(palette, ColorToken::TextMuted))
                            .child(title.text(locale)),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(isolate_technical_text(&text)),
                    ),
            )
            .child(
                row(cx)
                    .h(px(4.))
                    .rounded_full()
                    .bg(color(palette, ColorToken::WorkspaceRule))
                    .when(fraction > 0., |track| {
                        track.child(
                            div()
                                .h_full()
                                .w(marsa_ui::gpui::relative(fraction))
                                .rounded_full()
                                .bg(color(palette, token)),
                        )
                    }),
            )
    };
    row(cx)
        .gap_4()
        .text_size(ui_size(12.))
        .child(meter(
            gui::GUI_RESOURCE_CPU,
            ColorToken::ChartCpu,
            format!("{}%", usage.cpu),
            f32::from(usage.cpu) / 100.,
        ))
        .child(meter(
            gui::GUI_RESOURCE_MEMORY,
            ColorToken::ChartMemory,
            format!("{} MiB", usage.memory_mib),
            f32::from(usage.memory_mib) / 512.,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_only_match_the_exact_ten_service_sample() {
        for i in 0..10 {
            let id = ContainerId::parse(format!("{:08x}{i:056x}", 0xa238bf10u32 + i)).unwrap();
            assert_eq!(sample_index(&id), Some(i));
            let other =
                ContainerId::parse(format!("{:08x}{:056x}", 0xa238bf10u32 + i, i + 1)).unwrap();
            assert_eq!(sample_index(&other), None);
        }
    }
}
