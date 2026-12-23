//! The container total and lifecycle counts describe one inventory. Health
//! checks overlap those states, so keep them separate from the distribution.
use super::*;

// The disclosure owns only the resource shortcuts. Empty filters have no
// destinations, and alerts already provide actions for unhealthy and restarting
// containers. The ring needs restarting in its legend as well.
fn filters(c: &ContainerCounts, rail: bool) -> impl Iterator<Item = (StatusFilter, usize)> {
    [
        (StatusFilter::Running, c.running),
        (StatusFilter::Stopped, c.stopped),
        (StatusFilter::Paused, c.paused),
        (StatusFilter::Restarting, c.restarting),
        (StatusFilter::Other, c.other),
        (StatusFilter::Updates, c.updates),
        (StatusFilter::Healthy, c.healthy),
        (StatusFilter::HealthStarting, c.health_starting),
    ]
    .into_iter()
    .filter(move |&(f, n)| n > 0 && (rail || f != StatusFilter::Restarting))
}

fn shortcut(id: impl Into<marsa_ui::gpui::ElementId>, label: &str, count: Option<usize>) -> Button {
    let name = count.map_or_else(|| label.to_owned(), |n| format!("{label} {n}"));
    Button::new(id)
        .ghost()
        .rounded(px(controls::CORNER))
        .h(px(controls::ACTION))
        .px_2()
        .accessibility_label(name)
}

impl Desktop {
    pub(super) fn inventory(
        &self,
        s: &ScreenContext<'_>,
        group: Group,
        large: bool,
        cx: &Context<Self>,
    ) -> Div {
        let rail = group == Group::InventoryRail;
        let full = !large && group == Group::Single(0);
        let l = s.locale;
        let Some(data) = self.overview.sample.as_ref() else {
            return column().child(quiet(s).child(gui::GUI_OVERVIEW_MEASURING.text(l)));
        };
        let expanded = self.overview.resources_open;
        let policy = workspace::policy(cx);
        let chips = policy.status_chip;
        let total = data.containers.as_ref().map(|c| c.total);
        let overview = shortcut("dashboard-containers", Route::Containers.name(l), total)
            .child(
                row(l)
                    .gap_2()
                    .child(icon(s, Route::Containers.icon(), C::AccentDefault))
                    .child(heading(s, Route::Containers.name(l)))
                    .child(strong(s).child(number(total))),
            )
            .on_click(cx.listener(|d, _, w, cx| d.open_container_filter(StatusFilter::All, w, cx)));
        let toggle = disclosure(
            s,
            "overview-resources",
            expanded,
            gui::GUI_DASHBOARD_RESOURCES,
            gui::GUI_DASHBOARD_HIDE_RESOURCES,
        )
        .on_click(cx.listener(|d, _, _, cx| {
            d.overview.resources_open = !d.overview.resources_open;
            cx.notify();
        }));
        let ring = data
            .containers
            .as_ref()
            .filter(|c| c.total > 0 && policy.summary && (rail || full))
            .map(|c| {
                let ink = s
                    .palette
                    .with_appearance(marsa_ui::tokens::Appearance::Dark);
                // Lifecycle states are mutually exclusive. Health is a separate filter.
                let states = [c.running, c.paused, c.stopped, c.restarting, c.other];
                column()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .rounded(px(16.))
                    .bg(color(ink, C::BrandInk))
                    .text_color(color(ink, C::TextPrimary))
                    .p_3()
                    .child(crate::screens::containers::lifecycle_ring(
                        states,
                        l,
                        if rail { 128. } else { 96. },
                    ))
            });
        let group_row = || {
            if rail {
                column().gap_0()
            } else {
                row(l).flex_wrap().gap_x_1().gap_y_1()
            }
        };
        let mut states = group_row();
        let mut health = group_row();
        let mut has_health = false;
        let mut has_states = false;
        if let Some(c) = &data.containers {
            for (f, n) in filters(c, rail) {
                let check = matches!(f, StatusFilter::Healthy | StatusFilter::HealthStarting);
                let (path, token) = f.icon();
                let bg = match token {
                    C::StatusRunning => C::StatusRunningBg,
                    C::StatusPaused => C::StatusPausedBg,
                    C::StatusStarting => C::StatusStartingBg,
                    _ => C::StatusStoppedBg,
                };
                let choice = shortcut(("dash-filter", f as usize), f.label(l), Some(n))
                    .child(
                        row(l)
                            .when(rail, |v| v.w_full())
                            .gap_2()
                            .when(check, |v| v.child(icon(s, path, token).size(px(16.))))
                            .when(!chips && !check, |v| {
                                v.child(
                                    div()
                                        .size(px(7.))
                                        .rounded_full()
                                        .bg(color(s.palette, token)),
                                )
                            })
                            .child(quiet(s).text_sm().child(f.label(l)))
                            .when(rail, |v| v.child(div().flex_1()))
                            .child(
                                strong(s)
                                    .text_sm()
                                    .when(chips && !check, |v| {
                                        v.px_2()
                                            .rounded(px(8.))
                                            .bg(color(s.palette, bg))
                                            .text_color(color(s.palette, token))
                                    })
                                    .child(number(Some(n))),
                            ),
                    )
                    .on_click(cx.listener(move |d, _, w, cx| d.open_container_filter(f, w, cx)));
                if check {
                    has_health = true;
                    health = health.child(choice);
                } else {
                    has_states = true;
                    states = states.child(choice);
                }
            }
        }
        let states = has_states.then_some(states);
        let health = has_health.then_some(health);
        let inventory = if rail {
            column()
                .rounded(px(20.))
                .bg(color(s.palette, C::WorkspaceRail))
                .p_3()
                .child(row(l).justify_between().child(overview).child(toggle))
                .children(ring)
                .children(states)
                .children(health.map(|v| {
                    v.border_t_1()
                        .border_color(color(s.palette, C::WorkspaceRule))
                        .pt_1()
                }))
        } else {
            let heading = row(l)
                .flex_wrap()
                .gap_2()
                .child(overview)
                .when(full && states.is_some(), |v| {
                    v.child(
                        div()
                            .h(px(18.))
                            .w(px(1.))
                            .bg(color(s.palette, C::WorkspaceRule)),
                    )
                })
                .children(states.map(|v| v.min_w_0()));
            column().gap_2().child(
                row(l)
                    .w_full()
                    .gap_2()
                    .children(ring)
                    .child(
                        row(l)
                            .flex_1()
                            .min_w_0()
                            .flex_wrap()
                            .justify_between()
                            .gap_2()
                            .child(heading.min_w_0())
                            .children(health),
                    )
                    .child(toggle),
            )
        };
        if !expanded {
            return inventory;
        }
        inventory.child(self.resource_shortcuts(s, data, rail, full, cx))
    }

    fn resource_shortcuts(
        &self,
        s: &ScreenContext<'_>,
        data: &OverviewSample,
        rail: bool,
        full: bool,
        cx: &Context<Self>,
    ) -> Div {
        let l = s.locale;
        let mut stats = if rail {
            column()
                .gap_0()
                .border_t_1()
                .border_color(color(s.palette, C::WorkspaceRule))
                .pt_1()
        } else {
            column()
                .gap_1()
                .rounded(px(16.))
                .bg(color(s.palette, C::WorkspaceRail))
                .p_1()
        };
        let resources = [
            (Route::Images, data.images),
            (Route::Volumes, data.volumes),
            (Route::Networks, data.networks),
            (Route::Compose, data.stacks),
        ];
        let per_row = if rail {
            1
        } else if full {
            4
        } else {
            2
        };
        for group in resources.chunks(per_row) {
            let mut line = row(l).w_full();
            for (i, &(route, count)) in group.iter().enumerate() {
                let label = route.name(l);
                let action = shortcut(("dashboard-inventory", route as usize), label, count)
                    .flex_1()
                    .min_w_0()
                    .child(
                        row(l)
                            .gap_2()
                            .when(rail, |v| v.w_full())
                            .child(icon(s, route.icon(), C::TextMuted).size(px(16.)))
                            .child(quiet(s).text_sm().child(label))
                            .when(rail, |v| v.child(div().flex_1()))
                            .child(strong(s).text_sm().child(number(count))),
                    )
                    .on_click(cx.listener(move |d, _, _, cx| d.navigate(route, cx)));
                if i > 0 {
                    line = line.child(
                        div()
                            .w(px(1.))
                            .h(px(18.))
                            .bg(color(s.palette, C::WorkspaceRule)),
                    );
                }
                line = line.child(action);
            }
            stats = stats.child(line);
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_resources_does_not_fill_the_container_summary_with_empty_filters() {
        let counts = ContainerCounts {
            total: 18,
            running: 13,
            stopped: 5,
            healthy: 11,
            ..Default::default()
        };
        for rail in [true, false] {
            let entries = filters(&counts, rail).collect::<Vec<_>>();
            assert_eq!(entries.len(), 3);
            assert!(entries.contains(&(StatusFilter::Running, 13)));
            assert!(entries.contains(&(StatusFilter::Stopped, 5)));
            assert!(entries.contains(&(StatusFilter::Healthy, 11)));
        }
    }

    #[test]
    fn alert_links_stay_in_attention_and_the_ring_retains_its_legend() {
        let counts = ContainerCounts {
            total: 4,
            restarting: 2,
            running: 2,
            unhealthy: 1,
            health_starting: 1,
            ..Default::default()
        };
        assert_eq!(filters(&counts, false).count(), 2);
        assert!(filters(&counts, true).any(|(f, n)| f == StatusFilter::Restarting && n == 2));
        assert!(filters(&counts, false).any(|(f, _)| f == StatusFilter::HealthStarting));
        assert!(filters(&counts, true).all(|(f, _)| f != StatusFilter::Unhealthy));
        assert_eq!(filters(&ContainerCounts::default(), false).count(), 0);
    }
}
