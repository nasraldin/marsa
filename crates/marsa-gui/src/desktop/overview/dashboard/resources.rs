//! Bounded workload charts, resource shortcuts and engine-reported storage.
//! Per-core CPU, working sets and interface rates all refer to the same sample.
use super::*;

fn pin_key(scope: &str, project: bool, name: &str) -> u64 {
    // Display preference only. Resolve the actual target from the current
    // inventory each time, never from the fingerprint.
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    (scope, project, name).hash(&mut hash);
    hash.finish().max(1)
}

// Keep both workload panels in the same state while the first request is in flight.
fn empty_usage(data: Option<&OverviewUtilization>, monitoring: bool) -> TextKey {
    match data {
        _ if !monitoring => gui::GUI_DASHBOARD_OFF,
        None => gui::GUI_OVERVIEW_MEASURING,
        Some(sample) if sample.running == 0 => gui::GUI_OVERVIEW_NO_RUNNING,
        Some(_) => gui::GUI_DESKTOP_UNAVAILABLE,
    }
}

// Header commands and values share the same column centres in either direction.
fn metric_width(memory: bool) -> f32 {
    if memory { 90. } else { 68. }
}

impl Desktop {
    fn dash_sample(&self) -> Option<&OverviewUtilization> {
        self.overview.sample.as_ref()?.utilization.as_ref()
    }

    pub(super) fn workload(&self, s: &ScreenContext<'_>, group: Group, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let o = self.options.overview;
        let lanes = group == Group::ThreeColumns;
        let stacked = matches!(group, Group::ListsAndCharts | Group::ThreeColumns);
        let data = self.dash_sample();
        let usage = data.map(|v| v.usage.as_slice()).unwrap_or_default();
        let range = match o.seconds {
            15 => gui::GUI_DASHBOARD_SHORT,
            30 => gui::GUI_DASHBOARD_MEDIUM,
            _ => gui::GUI_DASHBOARD_LONG,
        };
        let mut panel = column().gap(px(if lanes { 6. } else { 12. })).child(
            row(l)
                .justify_between()
                .gap_1()
                .child(title(s, gui::GUI_DASHBOARD_WORKLOADS, "icons/activity.svg"))
                .child(
                    row(l)
                        .gap_1()
                        .child(quiet(s).text_sm().child(range.text(l)))
                        .child(
                            tool(
                                "dash-range",
                                gui::GUI_DASHBOARD_RANGE.text(l),
                                "icons/clock-3.svg",
                                color(s.palette, C::TextMuted),
                            )
                            .on_click(cx.listener(|d, _, w, cx| d.edit_overview(w, cx))),
                        ),
                ),
        );
        if !o.monitoring || usage.is_empty() {
            return panel.child(quiet(s).child(empty_usage(data, o.monitoring).text(l)));
        }
        panel = panel.flex_grow(1.).justify_between();
        let h = &self.overview.usage_history;
        let cpu = h.latest_engine(Metric::Cpu);
        let ram = h.latest_engine(Metric::Memory);
        let cpu_label = cpu.map(|v| format!("{v:.1}%"));
        let ram_label = ram.map(|n| disk_bytes(l, n as u64));
        let mut charts = if stacked {
            column().gap(px(if lanes { 8. } else { 16. }))
        } else {
            row(l).gap_4()
        };
        let height = match (stacked, o.compact) {
            _ if lanes => {
                if o.compact {
                    36.
                } else {
                    48.
                }
            }
            (true, false) => 98.,
            (true, true) => 68.,
            (false, false) => 68.,
            (false, true) => 44.,
        };
        for (k, value, metric) in [
            (gui::GUI_OVERVIEW_CPU, cpu_label, Metric::Cpu),
            (gui::GUI_SYSTEM_MACHINE_MEMORY, ram_label, Metric::Memory),
        ] {
            let tint = metric.color();
            charts = charts.child(
                column()
                    .when(!stacked, |v| v.flex_1())
                    .gap_2()
                    .child(
                        row(l)
                            .justify_between()
                            .gap_1()
                            .child(
                                quiet(s)
                                    .text_sm()
                                    .child(k.text(l))
                                    .id((
                                        "dashboard-usage-help",
                                        usize::from(metric == Metric::Memory),
                                    ))
                                    .tooltip(move |w, cx| {
                                        marsa_ui::gpui_component::tooltip::Tooltip::new(
                                            if metric == Metric::Memory {
                                                gui::GUI_DASHBOARD_USAGE_NOTE
                                            } else {
                                                gui::GUI_DASHBOARD_PER_CORE
                                            }
                                            .text(l),
                                        )
                                        .build(w, cx)
                                    }),
                            )
                            .child(
                                strong(s)
                                    .text_size(ui_size(if o.compact || lanes { 19. } else { 23. }))
                                    .text_color(color(s.palette, tint))
                                    .child(technical(value.as_deref().unwrap_or("—"))),
                            )
                            .when(!stacked, |v| v.flex_col().items_start()),
                    )
                    .child(h.engine_line(s, metric, None, height)),
            );
        }
        let partial = data.is_some_and(|v| v.running > usage.len())
            || usage
                .iter()
                .any(|r| r.memory_bytes.is_none() || r.cpu_percent.is_none());
        panel = panel.child(charts).child(
            row(l)
                .gap_2()
                .flex_wrap()
                .child(icon(s, "icons/network.svg", C::TextMuted))
                .child(quiet(s).text_sm().child(gui::GUI_DASHBOARD_TRAFFIC.text(l)))
                .when(stacked, |v| v.child(div().flex_1()))
                .children(h.network.map(|(rx, tx)| {
                    strong(s).text_sm().child(technical(&format!(
                        "↓ {}/s   ↑ {}/s",
                        disk_bytes(l, rx),
                        disk_bytes(l, tx)
                    )))
                }))
                .when(h.network.is_none(), |v| {
                    let label = if usage.iter().any(|row| row.network_bytes.is_some()) {
                        gui::GUI_OVERVIEW_MEASURING
                    } else {
                        gui::GUI_DESKTOP_UNAVAILABLE
                    };
                    v.child(quiet(s).text_sm().child(label.text(l)))
                }),
        );
        if let Some(v) = data.filter(|_| partial) {
            panel = panel.child(
                row(l)
                    .justify_between()
                    .flex_wrap()
                    .child(quiet(s).child(format!(
                        "{}  {} / {}",
                        gui::GUI_OVERVIEW_SAMPLED.text(l),
                        usage.len(),
                        v.running
                    )))
                    .child(quiet(s).child(gui::GUI_DASHBOARD_PARTIAL.text(l))),
            );
        }
        panel
    }

    fn pin_button(&self, token: u64, slot: usize, cx: &Context<Self>) -> Button {
        let pins = self.options.overview.pins;
        let on = pins.contains(&token);
        let full = !on && !pins.contains(&0);
        let label = if on {
            gui::GUI_DASHBOARD_UNPIN
        } else if full {
            gui::GUI_DASHBOARD_PINS_FULL
        } else {
            gui::GUI_DASHBOARD_PIN
        };
        tool(
            ("dashboard-pin", slot),
            label.text(self.locale),
            if on {
                "icons/star-fill.svg"
            } else {
                "icons/star.svg"
            },
            color(
                self.palette,
                if on { C::AccentDefault } else { C::TextMuted },
            ),
        )
        .disabled(full || self.editor_saving())
        .on_click(cx.listener(move |d, _, window, cx| {
            let mut next = d.current_options(cx);
            next.overview.toggle_pin(token);
            d.apply_options(next, window, cx);
            d.save_display(cx);
        }))
    }
    fn open_item(&self, id: ContainerId, name: &str, slot: usize, cx: &Context<Self>) -> Button {
        Button::new(("dashboard-item", slot))
            .ghost()
            .rounded(px(controls::CORNER))
            .h(px(controls::ACTION))
            .px_1()
            .min_w_0()
            .flex_1()
            .accessibility_label(name.to_owned())
            .tooltip(name.to_owned())
            .child(
                align(div().w_full().min_w_0().truncate().text_sm(), self.locale)
                    .child(technical(name)),
            )
            .on_click(cx.listener(move |d, _, _, cx| d.open_overview_container(id.clone(), cx)))
    }

    pub(super) fn consumers(&self, s: &ScreenContext<'_>, both: bool, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let by_memory = self.overview.rank_memory;
        let scope = self.environment.read(cx).settings_key();
        let mut entries = self
            .dash_sample()
            .into_iter()
            .flat_map(|v| v.usage.iter())
            .filter_map(|v| {
                let value = if by_memory {
                    v.memory_bytes.map(|n| n as f64)
                } else {
                    v.cpu_percent
                }?;
                Some((value, v))
            })
            .collect::<Vec<_>>();
        entries.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.id.cmp(&y.id)));
        let expanded = self.overview.ranking_open;
        let mut actions = row(l).gap_1();
        for (icon, tip, mem) in [
            ("icons/cpu.svg", gui::GUI_DASHBOARD_SORT_CPU, false),
            ("icons/memory-stick.svg", gui::GUI_DASHBOARD_SORT_RAM, true),
        ] {
            let active = by_memory == mem;
            let ink = if active {
                C::AccentDefault
            } else {
                C::TextMuted
            };
            let command = tool(tip.text(l), tip.text(l), icon, color(s.palette, ink))
                .when(active, |v| v.bg(color(s.palette, C::AccentSubtle)))
                .on_click(cx.listener(move |d, _, _, cx| {
                    d.overview.rank_memory = mem;
                    cx.notify();
                }));
            actions = if both {
                actions.child(
                    row(l)
                        .w(px(metric_width(mem)))
                        .justify_center()
                        .child(command),
                )
            } else {
                actions.child(command)
            };
        }
        if entries.len() > 3 {
            actions = actions.child(
                disclosure(
                    s,
                    "overview-ranking",
                    expanded,
                    gui::GUI_DASHBOARD_MORE,
                    gui::GUI_DASHBOARD_LESS,
                )
                .on_click(cx.listener(|d, _, _, cx| {
                    d.overview.ranking_open = !d.overview.ranking_open;
                    cx.notify();
                })),
            );
        } else if both {
            actions = actions.child(div().w(px(controls::ACTION)));
        }
        let mut list = column()
            .gap(px(
                if workspace::policy(cx).raised_cards && !self.options.overview.compact {
                    12.
                } else {
                    4.
                },
            ))
            .child(
                row(l)
                    .justify_between()
                    .flex_wrap()
                    .gap_1()
                    .child(title(s, gui::GUI_DASHBOARD_CONSUMERS, "icons/boxes.svg"))
                    .child(actions),
            );
        if entries.is_empty() {
            let key = empty_usage(self.dash_sample(), self.options.overview.monitoring);
            return list.child(quiet(s).child(key.text(l)));
        }
        for (i, (_, v)) in entries
            .into_iter()
            .take(if expanded { 5 } else { 3 })
            .enumerate()
        {
            let metric = if by_memory {
                Metric::Memory
            } else {
                Metric::Cpu
            };
            let reading = |memory: bool| {
                let label = if memory {
                    v.memory_bytes.map(|value| disk_bytes(l, value))
                } else {
                    v.cpu_percent.map(|value| format!("{value:.1}%"))
                };
                let text = if memory == by_memory {
                    strong(s)
                } else {
                    quiet(s)
                };
                text.text_sm()
                    .w(px(metric_width(memory)))
                    .flex_shrink_0()
                    .text_center()
                    .child(technical(label.as_deref().unwrap_or("—")))
            };
            let id = v.id.clone();
            let terminal = tool(
                ("dashboard-terminal", i),
                gui::GUI_DESKTOP_CONTAINERS_TERMINAL_TAB.text(l),
                "icons/terminal.svg",
                color(s.palette, C::TextMuted),
            )
            .on_click(cx.listener(move |d, _, _, cx| {
                let endpoint = d.active_workspace(cx).map(|w| w.endpoint.clone());
                if endpoint.is_none() && !d.environment.read(cx).includes_marsa() {
                    return;
                }
                d.navigate(Route::Containers, cx);
                d.containers.update(cx, |view, cx| {
                    view.terminal_from_overview(id.clone(), endpoint, cx)
                });
            }));
            list = list.child(
                row(l)
                    .w_full()
                    .h(px(controls::ACTION))
                    .gap_1()
                    .child(self.pin_button(pin_key(&scope, false, v.id.as_str()), i, cx))
                    .child(self.open_item(v.id.clone(), &v.name, i, cx))
                    .when(expanded, |row| {
                        row.child(self.overview.usage_history.bars(s, &v.id, metric))
                    })
                    .when(both || !by_memory, |v| v.child(reading(false)))
                    .when(both || by_memory, |v| v.child(reading(true)))
                    .child(terminal),
            );
        }
        list
    }

    pub(in crate::desktop) fn dashboard_pins(&self, cx: &Context<Self>) -> Div {
        let scope = self.environment.read(cx).settings_key();
        let state = self.active_workspace(cx).map_or(&self.state, |w| &w.state);
        let rows = state.containers();
        let projects = state.compose_projects();
        if !self.environment.read(cx).includes_marsa() && self.active_workspace(cx).is_none() {
            return column();
        }
        let mut candidates = projects
            .keys()
            .map(|n| (pin_key(&scope, true, n), n.as_str()))
            .chain(rows.values().map(|r| {
                (
                    pin_key(&scope, false, r.id.as_str()),
                    r.names
                        .first()
                        .map(|n| n.trim_start_matches('/'))
                        .unwrap_or(r.id.as_str()),
                )
            }))
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(k, _)| !self.options.overview.pins.contains(k));
        let mut reset = self.current_options(cx);
        reset.overview.pins = [0; 12];
        column()
            .when(self.options.overview.pins[0] != 0, |v| {
                v.child(
                    tool(
                        "clear-pins",
                        gui::GUI_DASHBOARD_CLEAR_PINS.text(self.locale),
                        "icons/star-off.svg",
                        color(self.palette, C::TextMuted),
                    )
                    .on_click(cx.listener(move |d, _, w, cx| d.apply_options(reset, w, cx))),
                )
            })
            .children(
                candidates
                    .iter()
                    .take(32)
                    .enumerate()
                    .map(|(i, (key, name))| {
                        row(self.locale)
                            .gap_2()
                            .child(self.pin_button(*key, 100 + i, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .child(technical(name)),
                            )
                    }),
            )
    }

    pub(super) fn favorites(&self, s: &ScreenContext<'_>, shelf: bool, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let scope = self.environment.read(cx).settings_key();
        let policy = workspace::policy(cx);
        let pins = &self.options.overview.pins;
        let index = &self.overview.index;
        let mut list = column().gap_1().child(
            row(l)
                .justify_between()
                .child(title(
                    s,
                    gui::GUI_DASHBOARD_FAVORITES,
                    Route::Compose.icon(),
                ))
                .child(link(
                    s,
                    "dashboard-projects",
                    Route::Compose,
                    gui::GUI_DASHBOARD_VIEW,
                    cx,
                )),
        );
        let mut projects = index
            .projects
            .iter()
            .map(|(name, p)| (pin_key(&scope, true, name), name, p))
            .collect::<Vec<_>>();
        projects.sort_by_key(|(key, _, p)| (!pins.contains(key), p.issues == 0, p.running == 0));
        let mut project_rows = if shelf {
            row(l).w_full().flex_wrap().gap_4()
        } else {
            column().gap(px(if policy.tint_projects { 10. } else { 4. }))
        };
        for (i, (key, name, p)) in projects
            .into_iter()
            .enumerate()
            .take_while(|(i, (key, _, _))| *i < 3 || pins.contains(key))
        {
            let name = name.clone();
            let token = if p.issues > 0 {
                C::StatusWarning
            } else if p.running == p.total {
                C::StatusRunning
            } else {
                C::TextMuted
            };
            let [tile, ink, wash] = s.palette.project_mark(Some(&name));
            let mut symbol = icon(
                s,
                if p.issues > 0 {
                    "icons/triangle-alert.svg"
                } else {
                    "icons/layers.svg"
                },
                token,
            )
            .size(px(16.));
            let mark = if shelf {
                let background = if p.issues > 0 {
                    color(s.palette, C::StatusWarningBg)
                } else {
                    symbol = symbol.text_color(Hsla::from(ink));
                    Hsla::from(tile)
                };
                div().rounded(px(9.)).bg(background).p_2().child(symbol)
            } else {
                div().child(symbol)
            };
            let count = row(l)
                .gap_2()
                .when(
                    policy.tint_projects && !self.options.overview.compact,
                    |v| {
                        v.child(crate::screens::containers::project_meter(
                            p.total, p.running, s.palette, cx,
                        ))
                    },
                )
                .when(policy.project_meter && !policy.tint_projects, |v| {
                    v.child(div().w(px(62.)).child(capacity_bar(
                        s,
                        Some(p.running as f64 / p.total as f64),
                        token,
                    )))
                })
                .child(quiet(s).child(gui::GUI_DESKTOP_RUNNING.text(l)))
                .child(
                    strong(s)
                        .text_sm()
                        .when(shelf, |v| {
                            let surface = match token {
                                C::StatusWarning => C::StatusWarningBg,
                                C::StatusRunning => C::StatusRunningBg,
                                _ => C::StatusStoppedBg,
                            };
                            v.rounded(px(8.))
                                .px_2()
                                .py_1()
                                .bg(color(s.palette, surface))
                                .text_color(color(s.palette, token))
                        })
                        .child(technical(&format!("{}/{}", p.running, p.total))),
                );
            let mut body = row(l).w_full().gap_2().child(mark).child(
                align(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .when(shelf, |v| v.font_weight(FontWeight::SEMIBOLD)),
                    l,
                )
                .child(technical(&name)),
            );
            let footer = if shelf {
                Some(count.px_1())
            } else {
                body = body.child(count);
                None
            };
            let pin = self.pin_button(key, i + 10, cx);
            let open = Button::new(("dash-project", i))
                .ghost()
                .h(px(controls::ACTION))
                .px_1()
                .rounded(px(controls::CORNER))
                .flex_1()
                .min_w_0()
                .tooltip(name.clone())
                .accessibility_label(name.clone())
                .child(body)
                .on_click(cx.listener(move |d, _, w, cx| {
                    d.navigate(Route::Containers, cx);
                    d.containers
                        .update(cx, |v, cx| v.project_from_overview(name.clone(), w, cx));
                }));
            let line = row(l).gap_1().w_full();
            let item = if shelf {
                card(column().min_w(px(260.)).flex_1().p_3().gap_1(), s)
                    .child(line.child(open).child(pin))
                    .children(footer)
            } else {
                line.when(policy.tint_projects, |v| {
                    v.rounded(px(controls::CORNER)).bg(Hsla::from(wash)).p_1()
                })
                .child(pin)
                .child(open)
            };
            project_rows = project_rows.child(item);
        }
        if !index.projects.is_empty() {
            list = list.child(project_rows);
        }
        let endpoint = self.active_workspace(cx).map(|w| &w.endpoint);
        let recent = self.containers.read(cx).recent_for(endpoint);
        let mut shown = 0;
        for (id, (name, state)) in index.containers.iter().filter(|_| pins[0] != 0) {
            let key = pin_key(&scope, false, id.as_str());
            if pins.contains(&key) {
                list = list.child(
                    row(l)
                        .gap_2()
                        .child(self.pin_button(key, 30 + shown, cx))
                        .child(self.open_item(id.clone(), name, 30 + shown, cx))
                        .child(quiet(s).child(state.label(l))),
                );
                shown += 1;
            }
        }
        let mut recents = recent
            .iter()
            .filter(|id| !pins.contains(&pin_key(&scope, false, id.as_str())))
            .filter_map(|id| Some((id, &index.containers.get(id)?.0)))
            .take(3)
            .peekable();
        if recents.peek().is_some() {
            list = list.child(quiet(s).pt_2().child(gui::GUI_DASHBOARD_RECENT.text(l)));
            for (i, (id, name)) in recents.enumerate() {
                list = list.child(
                    row(l)
                        .gap_1()
                        .child(self.pin_button(pin_key(&scope, false, id.as_str()), 50 + i, cx))
                        .child(self.open_item(id.clone(), name, 50 + i, cx)),
                );
            }
        } else if shown == 0 && index.projects.is_empty() {
            list = list.child(quiet(s).child(gui::GUI_DASHBOARD_PIN_HELP.text(l)));
        }
        list
    }

    pub(super) fn activity(&self, s: &ScreenContext<'_>, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let mut list = column().gap_1().child(
            row(l)
                .justify_between()
                .child(title(
                    s,
                    gui::GUI_DESKTOP_RECENT_ACTIVITY,
                    Route::Activity.icon(),
                ))
                .child(
                    row(l)
                        .gap_1()
                        .child(quiet(s).child(gui::GUI_DASHBOARD_EVENTS.text(l)))
                        .child(link(
                            s,
                            "dashboard-activity",
                            Route::Activity,
                            gui::GUI_DASHBOARD_VIEW,
                            cx,
                        )),
                ),
        );
        let Some(events) = &self.overview.events else {
            let key = if !self.options.overview.monitoring {
                gui::GUI_DASHBOARD_OFF
            } else if !self.overview.plan.activity {
                gui::GUI_ENVIRONMENT_MONITORING_ACTIVITY_DISABLED
            } else if self.notifications.pending {
                gui::GUI_OVERVIEW_MEASURING
            } else {
                gui::GUI_DASHBOARD_EVENTS_UNAVAILABLE
            };
            return list.child(quiet(s).child(key.text(l)));
        };
        for e in &events.rows {
            let time = e.age(l);
            let route = e.route;
            let action = e.label(l);
            let subject = e.subject(l);
            list = list.child(
                row(l)
                    .gap_2()
                    .h(px(controls::ACTION))
                    .child(
                        icon(
                            s,
                            route.icon(),
                            if e.warning {
                                C::StatusWarning
                            } else {
                                C::TextMuted
                            },
                        )
                        .size(px(16.)),
                    )
                    .child(strong(s).text_sm().max_w(px(140.)).truncate().child(action))
                    .child(
                        quiet(s)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .child(subject),
                    )
                    .child(quiet(s).child(time)),
            );
        }
        if self.environment.read(cx).includes_marsa() && !self.history.is_empty() {
            for &state in self.history.iter().rev().take(2) {
                list = list.child(
                    row(l)
                        .gap_2()
                        .child(icon(s, Route::Machine.icon(), C::TextMuted))
                        .child(quiet(s).child(gui::GUI_DASHBOARD_RUNTIME.text(l)))
                        .child(status::inline_badge(
                            l,
                            s.palette,
                            Some(state),
                            status::text(l, Some(state)),
                        )),
                );
            }
        }
        list.when(events.rows.is_empty(), |v| {
            v.child(quiet(s).child(gui::GUI_DASHBOARD_EVENTS_EMPTY.text(l)))
        })
    }

    pub(super) fn storage(&self, s: &ScreenContext<'_>, cx: &Context<Self>) -> Div {
        let l = s.locale;
        let mut list = column().child(
            row(l)
                .justify_between()
                .gap_2()
                .child(title(
                    s,
                    gui::GUI_OVERVIEW_DISK_USAGE,
                    "icons/hard-drive.svg",
                ))
                .child(link(
                    s,
                    "dashboard-storage",
                    Route::Disk,
                    gui::GUI_DASHBOARD_CLEANUP,
                    cx,
                )),
        );
        let Some(d) = &self.overview.disk else {
            return list.child(
                quiet(s).child(
                    if !self.options.overview.monitoring {
                        gui::GUI_DASHBOARD_OFF
                    } else if self.overview.disk_pending {
                        gui::GUI_OVERVIEW_MEASURING
                    } else {
                        gui::GUI_DESKTOP_UNAVAILABLE
                    }
                    .text(l),
                ),
            );
        };
        let entries = [
            (Route::Images.name(l), d.images, C::DiskImages),
            (Route::Containers.name(l), d.containers, C::DiskContainers),
            (Route::Volumes.name(l), d.volumes, C::DiskVolumes),
            (
                gui::GUI_DESKTOP_BUILD_CACHE.text(l),
                d.build_cache,
                C::DiskBuildCache,
            ),
        ];
        let show = d.reclaimable.iter().any(Option::is_some);
        if show {
            list = list.child(
                row(l)
                    .justify_between()
                    .child(
                        quiet(s)
                            .child(gui::GUI_OVERVIEW_DISK_ACCOUNTING.text(l))
                            .flex_1(),
                    )
                    .child(quiet(s).child(gui::GUI_DASHBOARD_RECLAIM.text(l))),
            );
        }
        for (i, (label, value, token)) in entries.into_iter().enumerate() {
            let bytes = |v: Option<u64>| {
                technical(&v.map(|v| disk_bytes(l, v)).unwrap_or_else(|| "—".into()))
            };
            list = list.child(
                row(l)
                    .gap_2()
                    .child(
                        div()
                            .size(px(9.))
                            .rounded_full()
                            .bg(color(s.palette, token)),
                    )
                    .child(div().flex_1().text_sm().child(label))
                    .child(strong(s).text_sm().child(bytes(value)))
                    .when(show, |v| {
                        v.child(
                            quiet(s)
                                .w(px(100.))
                                .text_center()
                                .child(bytes(d.reclaimable[i])),
                        )
                    }),
            );
        }
        list.child(
            quiet(s).child(
                if show {
                    gui::GUI_DASHBOARD_REVIEW_SPACE
                } else {
                    gui::GUI_OVERVIEW_DISK_ACCOUNTING
                }
                .text(l),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exits_require_an_explicit_failure() {
        assert!(bad_exit("exited", "Exited (137) 2 hours ago"));
        assert!(!bad_exit("exited", "Exited (0) 2 hours ago"));
        assert!(!bad_exit("running", "Exited (1)"));
        assert!(!bad_exit("exited", "unknown"));
    }
    #[test]
    fn favorites_are_scoped_by_environment_and_kind() {
        assert_ne!(pin_key("a", true, "api"), pin_key("b", true, "api"));
        assert_ne!(pin_key("a", true, "api"), pin_key("a", false, "api"));
    }

    #[test]
    fn no_readings_distinguishes_startup_paused_empty_and_unavailable() {
        let mut sample = OverviewUtilization {
            running: 0,
            usage: Vec::new(),
        };
        assert_eq!(empty_usage(None, true), gui::GUI_OVERVIEW_MEASURING);
        assert_eq!(empty_usage(None, false), gui::GUI_DASHBOARD_OFF);
        assert_eq!(
            empty_usage(Some(&sample), true),
            gui::GUI_OVERVIEW_NO_RUNNING
        );
        sample.running = 2;
        assert_eq!(
            empty_usage(Some(&sample), true),
            gui::GUI_DESKTOP_UNAVAILABLE
        );
    }
}
