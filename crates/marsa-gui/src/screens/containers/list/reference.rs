//! Review-specific table contributions. Commands still resolve an endpoint and
//! full ID through ContainerView. Never use a short display ID as a target.
use super::*;
use crate::screens::containers::Tab;
use marsa_ui::{
    gpui::{ClipboardItem, WeakEntity},
    gpui_component::menu::PopupMenu,
};

use marsa_ui::preferences::WorkspacePreferences;

// GPUI keeps a built menu until dismissal. Changing the scope also retires
// the translated labels and palette captured by an open popup.
pub(super) fn popup_scope(locale: Locale, palette: Palette) -> usize {
    2 * usize::from(locale == Locale::Arabic) + usize::from(palette.is_dark())
}

// Resolve the current profile at activation. PopupMenu keeps the menu's
// original closure alive until dismissal, even across a programmatic change.
pub(super) fn update_options(
    window: &mut Window,
    cx: &mut App,
    edit: impl FnOnce(&mut WorkspacePreferences),
) {
    let mut options = workspace::columns(cx).0;
    options.compact = workspace::density(cx) == Density::Compact;
    edit(&mut options);
    window.dispatch_action(Box::new(crate::desktop::ChangeResourceView(options)), cx);
}

fn choice(
    title: &'static str,
    selected: bool,
    change: fn(&mut WorkspacePreferences),
) -> PopupMenuItem {
    PopupMenuItem::new(title)
        .checked(selected)
        .on_click(move |_, window, cx| {
            // Dispatch after the popup restores focus to the workspace.
            window.defer(cx, move |window, cx| update_options(window, cx, change));
        })
}

pub(super) fn status(entry: &ContainerSummary, presentation: &RowPresentation, cx: &App) -> Div {
    let RowPresentation {
        palette,
        locale,
        layout,
        density,
        ..
    } = *presentation;
    let state = entry.state();
    let (en, ar) = state_label(state);
    let label = match state {
        "dead" => gui::GUI_WORKSPACE_DEAD.text(locale),
        "exited" => gui::GUI_WORKSPACE_EXITED.text(locale),
        "restarting" => gui::GUI_OVERVIEW_RESTARTING.text(locale),
        _ => copy(locale, en, ar),
    };
    let tint = match state {
        "running" => ColorToken::StatusRunning,
        "paused" => ColorToken::StatusPaused,
        "restarting" => ColorToken::StatusStarting,
        "dead" => ColorToken::StatusError,
        _ => ColorToken::StatusStopped,
    };
    let health = match entry.health() {
        Some("healthy") => Some((gui::GUI_OVERVIEW_HEALTHY, ColorToken::TextMuted)),
        Some("unhealthy") => Some((gui::GUI_OVERVIEW_UNHEALTHY, ColorToken::StatusError)),
        Some("starting") => Some((gui::GUI_OVERVIEW_HEALTH_STARTING, ColorToken::StatusWarning)),
        _ => None,
    };
    let mut state_line = row(cx)
        .items_center()
        .gap_2()
        .text_color(color(palette, tint))
        .text_size(ui_size(13.))
        .child(
            div()
                .size(px(7.))
                .rounded_full()
                .flex_shrink_0()
                .bg(color(palette, tint)),
        )
        .child(label);
    if presentation.policy.status_chip
        && layout.state >= 200
        && presentation.mode == ViewMode::Table
    {
        let surface = match state {
            "running" => ColorToken::StatusRunningBg,
            "paused" => ColorToken::StatusPausedBg,
            "restarting" => ColorToken::StatusStartingBg,
            _ => ColorToken::WorkspaceRail,
        };
        state_line = row(cx).items_center().gap_2().child(
            state_line
                .rounded(px(10.))
                .px_2()
                .py_1()
                .bg(color(palette, surface)),
        );
    }
    if let Some((key, tint)) = health {
        let health = div()
            .min_w_0()
            .truncate()
            .text_color(color(palette, tint))
            .text_size(ui_size(12.))
            .child(key.text(locale));
        if presentation.mode == ViewMode::Table
            && layout.state < 180
            && (density != Density::Compact || presentation.stacked)
        {
            return div()
                .flex()
                .flex_col()
                .line_height(px(20.))
                .child(state_line)
                .child(health.padding_start(px(15.), cx));
        }
        state_line = state_line.child(health);
    }
    state_line
}

pub(super) fn inspect_menu(
    mut menu: PopupMenu,
    view: &WeakEntity<ContainerView>,
    target: &ContainerTarget,
    cx: &App,
    locale: Locale,
) -> PopupMenu {
    for (tab, label) in [
        (Tab::Logs, gui::GUI_DESKTOP_CONTAINERS_LOGS_TAB),
        (Tab::Terminal, gui::GUI_DESKTOP_CONTAINERS_TERMINAL_TAB),
        (Tab::Inspect, gui::GUI_DESKTOP_CONTAINERS_INSPECT_TAB),
    ] {
        let view = view.clone();
        let target = target.clone();
        menu = menu.item(
            PopupMenuItem::new(label.text(locale)).on_click(move |_, _, cx| {
                let _ = view.update(cx, |view, cx| {
                    view.open_detail(target.clone(), cx);
                    if view.focused.as_ref() == Some(&target) {
                        view.set_tab(tab, cx);
                    }
                });
            }),
        );
    }
    let id = target.id().clone();
    if let Some(entity) = view.upgrade()
        && let Some(entry) = entity
            .read(cx)
            .target_state(target)
            .and_then(|s| s.container(&id))
    {
        let image = entry.image.clone();
        menu = menu.item(
            PopupMenuItem::new(gui::GUI_RESOURCE_COPY_IMAGE.text(locale)).on_click(
                move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(image.clone())),
            ),
        );
        let ports = port_mappings(entry);
        if !ports.is_empty() {
            menu = menu.item(
                PopupMenuItem::new(gui::GUI_RESOURCE_COPY_PORTS.text(locale)).on_click(
                    move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(ports.clone())),
                ),
            );
        }
    }
    menu.item(
        PopupMenuItem::new(gui::GUI_WORKSPACE_COPY_ID.text(locale))
            .icon(IconName::Copy)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(id.as_str().to_owned()))
            }),
    )
    .separator()
}

impl ContainerView {
    /// Resolve the anchor only on Shift activation, in the current displayed
    /// order. Group rows and all external identities are deliberately skipped.
    pub(in crate::screens::containers) fn select_row(
        &mut self,
        id: ContainerId,
        checked: bool,
        shift: bool,
    ) {
        if self.state.container(&id).is_none() {
            return;
        }
        let selection = Rc::make_mut(&mut self.selected);
        let mut edit = |key: &ContainerId| {
            if checked {
                selection.insert(key.clone());
            } else {
                selection.remove(key);
            }
        };
        if shift
            && let (Some(anchor), Some(projection)) = (&self.selection_anchor, &self.projection)
        {
            let pos =
                |id: &ContainerId| projection.rows.iter().position(|r| local_id(r) == Some(id));
            if let (Some(a), Some(b)) = (pos(anchor), pos(&id)) {
                for key in projection.rows[a.min(b)..=a.max(b)]
                    .iter()
                    .filter_map(local_id)
                {
                    edit(key);
                }
                return;
            }
        }
        edit(&id);
        self.selection_anchor = Some(id);
    }
}

/// Each slot represents one running service for small projects. A constant
/// width ratio replaces individual marks for larger deployments.
pub(crate) fn project_meter(count: usize, running: usize, palette: Palette, cx: &App) -> Div {
    let n = count.clamp(1, 8);
    let filled = (running * n).checked_div(count).unwrap_or_default();
    row(cx).gap(px(2.)).items_center().children((0..n).map(|i| {
        div().w(px(6.)).h(px(9.)).rounded(px(2.)).bg(color(
            palette,
            if i < filled {
                ColorToken::StatusRunning
            } else {
                ColorToken::BorderControl
            },
        ))
    }))
}

pub(super) fn mode_menu(
    mode: ViewMode,
    appearance: (Locale, Palette),
    fixture: bool,
    cx: &Context<ContainerView>,
) -> impl IntoElement + use<> {
    let (locale, palette) = appearance;
    let cards = mode == ViewMode::Cards;
    let (title, icon) = if cards {
        (gui::GUI_DESKTOP_CARDS, "icons/layout-grid.svg")
    } else {
        (gui::GUI_RESOURCE_TABLE, "icons/table-2.svg")
    };
    Button::new(("container-view", popup_scope(locale, palette)))
        .ghost()
        .rounded(px(16.))
        .h(px(36.))
        .px_2()
        .accessibility_label(title.text(locale))
        .child(
            row(cx)
                .items_center()
                .gap_2()
                .child(Icon::default().path(icon).size(px(17.)))
                .child(title.text(locale))
                .child(Icon::new(IconName::ChevronDown).size(px(14.))),
        )
        .dropdown_menu(move |menu, _, cx| {
            let options = workspace::columns(cx).0;
            let prefs = options.containers;
            let menu = menu
                .max_h(px(412.))
                .scrollable(true)
                .item(choice(gui::GUI_RESOURCE_TABLE.text(locale), !cards, |o| {
                    o.containers.cards = false
                }))
                .item(choice(gui::GUI_DESKTOP_CARDS.text(locale), cards, |o| {
                    o.containers.cards = true
                }))
                .separator()
                .item(choice(
                    gui::GUI_WORKSPACE_COMPACT.text(locale),
                    workspace::density(cx) == Density::Compact,
                    |o| o.compact = !o.compact,
                ))
                .item(choice(
                    gui::GUI_RESOURCE_GROUP.text(locale),
                    !prefs.flat,
                    |o| o.containers.flat = !o.containers.flat,
                ))
                .item(choice(
                    gui::GUI_RESOURCE_DESCENDING.text(locale),
                    prefs.descending,
                    |o| o.containers.descending = !o.containers.descending,
                ));
            let metrics = if fixture {
                gui::GUI_RESOURCE_SAMPLE.text(locale)
            } else {
                gui::GUI_RESOURCE_METRICS.text(locale)
            };
            let menu = if cards {
                menu.item(
                    choice(metrics, fixture && prefs.metrics, |o| {
                        o.containers.metrics = !o.containers.metrics
                    })
                    .disabled(!fixture),
                )
            } else {
                menu.separator()
                    .label(gui::GUI_DESKTOP_COLUMNS.text(locale))
                    .item(choice(
                        gui::GUI_DESKTOP_PORTS.text(locale),
                        options.show_ports,
                        |o| o.show_ports = !o.show_ports,
                    ))
                    .item(choice(
                        gui::GUI_DESKTOP_AGE.text(locale),
                        options.show_age,
                        |o| o.show_age = !o.show_age,
                    ))
                    .item(choice(
                        gui::GUI_WORKSPACE_ID.text(locale),
                        options.show_id,
                        |o| o.show_id = !o.show_id,
                    ))
                    .item(
                        choice(metrics, fixture && prefs.table_metrics, |o| {
                            o.containers.table_metrics = !o.containers.table_metrics
                        })
                        .disabled(!fixture),
                    )
                    .item(
                        choice(
                            gui::GUI_RESOURCE_PORTS_FIRST.text(locale),
                            prefs.ports_first,
                            |o| o.containers.ports_first = !o.containers.ports_first,
                        )
                        .disabled(!options.show_ports),
                    )
                    .item(choice(
                        gui::GUI_RESOURCE_STACK.text(locale),
                        prefs.stacked,
                        |o| o.containers.stacked = !o.containers.stacked,
                    ))
                    .item(
                        choice(
                            gui::GUI_RESOURCE_WIDE_IMAGE.text(locale),
                            prefs.wide_image,
                            |o| o.containers.wide_image = !o.containers.wide_image,
                        )
                        .disabled(prefs.stacked),
                    )
            };
            menu.separator().item(
                PopupMenuItem::new(gui::GUI_RESOURCE_RESET.text(locale)).on_click(
                    |_, window, cx| {
                        window.defer(cx, |window, cx| {
                            update_options(window, cx, WorkspacePreferences::reset_resource)
                        });
                    },
                ),
            )
        })
}

pub(super) fn project_filter(
    active: Option<&str>,
    projects: Rc<BTreeSet<String>>,
    query: String,
    appearance: (Locale, Palette),
    narrow: bool,
    cx: &Context<ContainerView>,
) -> impl IntoElement + use<> {
    let (locale, palette) = appearance;
    let view = cx.entity().downgrade();
    let all = gui::GUI_WORKSPACE_PROJECTS.text(locale);
    let label = active
        .map(isolate_technical_text)
        .unwrap_or_else(|| all.into());
    let active = active.map(str::to_owned);
    Button::new(("container-project", popup_scope(locale, palette)))
        .ghost()
        .rounded(px(16.))
        .h(px(36.))
        .px_2()
        .accessibility_label(format!(
            "{} · {label}",
            gui::GUI_WORKSPACE_PROJECT_FILTER.text(locale)
        ))
        .tooltip(label.clone())
        .child(
            row(cx)
                .gap_1()
                .items_center()
                .child(Icon::default().path("icons/layers.svg").size(px(16.)))
                .when(!narrow || active.is_some(), |r| {
                    r.child(
                        div()
                            .max_w(px(if narrow { 72. } else { 148. }))
                            .truncate()
                            .child(label),
                    )
                })
                .child(Icon::new(IconName::ChevronDown).size(px(14.))),
        )
        .dropdown_menu(move |menu, _, _| {
            // Bound popup construction. Search remains available across modes.
            let large = projects.len() > 100;
            let options = projects
                .iter()
                .filter(|name| !large || query.is_empty() || name.to_lowercase().contains(&query))
                .take(100);
            let menu = if large {
                menu.label(gui::GUI_WORKSPACE_NARROW_PROJECTS.text(locale))
            } else {
                menu
            };
            std::iter::once(None).chain(options.map(Some)).fold(
                menu.max_h(px(360.)).scrollable(true),
                |menu, project| {
                    let weak = view.clone();
                    let name = project.cloned();
                    menu.item(
                        PopupMenuItem::new(
                            project
                                .map(|s| isolate_technical_text(s))
                                .unwrap_or_else(|| all.into()),
                        )
                        .checked(active == name)
                        .on_click(move |_, _, cx| {
                            let _ = weak.update(cx, |view, cx| {
                                view.project = name.clone();
                                view.list_scroll
                                    .scroll_to_item_strict(0, marsa_ui::gpui::ScrollStrategy::Top);
                                cx.notify();
                            });
                        }),
                    )
                },
            )
        })
}

/// Project identity is stable across sorting, filtering and presentation changes.
pub(super) fn project_tile(
    palette: Palette,
    project: Option<&str>,
    density: Density,
    service: Option<&ContainerSummary>,
) -> Div {
    let [tile, ink, _] = palette.project_mark(project).map(Hsla::from);
    let size = match (density, service.is_some()) {
        (Density::Compact, false) => 27.,
        (Density::Compact, true) | (_, false) => 34.,
        (_, true) => 44.,
    };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.32))
        .bg(tile)
        .child(
            Icon::empty()
                .path(if let Some(entry) = service {
                    match entry
                        .image
                        .split([':', '@'])
                        .next()
                        .and_then(|repo| repo.rsplit('/').next())
                    {
                        Some("postgres" | "redis") => "icons/database.svg",
                        Some("grafana" | "prometheus") => "icons/chart-line.svg",
                        Some("mailpit") => "icons/mail.svg",
                        Some("nginx") => "icons/server.svg",
                        _ => "icons/box.svg",
                    }
                } else if project.is_some() {
                    "icons/layers.svg"
                } else {
                    "icons/boxes.svg"
                })
                .size(px(size * 0.57))
                .text_color(ink),
        )
}

pub(super) fn running_ratio(running: usize, count: usize, locale: Locale) -> String {
    let ratio = isolate_technical_text(&format!("{running}/{count}"));
    let state = gui::GUI_DESKTOP_RUNNING.text(locale);
    format!("{ratio} {state}")
}

pub(super) fn project_warning(unhealthy: usize, palette: Palette, locale: Locale, cx: &App) -> Div {
    let warning = gui::GUI_WORKSPACE_ATTENTION.text(locale);
    row(cx)
        .items_center()
        .gap_1()
        .text_color(color(palette, ColorToken::StatusError))
        .text_size(ui_size(12.))
        .child(
            Icon::default()
                .path("icons/triangle-alert.svg")
                .size(px(15.)),
        )
        .child(format!("{warning} · {unhealthy}"))
}

pub(super) fn project_footer(
    project: Option<&str>,
    summary: &ProjectSnapshot,
    palette: Palette,
    locale: Locale,
    cx: &App,
) -> Div {
    let footer = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .gap_1()
        .text_color(color(palette, ColorToken::TextMuted));
    let Some(name) = project else {
        return footer.child(gui::GUI_DESKTOP_STANDALONE.text(locale));
    };
    footer
        .child(div().truncate().child(isolate_technical_text(name)))
        .child(
            row(cx)
                .items_center()
                .gap_2()
                .text_size(ui_size(12.))
                .child(div().min_w_0().truncate().child(running_ratio(
                    summary.running,
                    summary.count,
                    locale,
                )))
                .when(summary.unhealthy > 0, |line| {
                    use marsa_ui::{
                        gpui::StatefulInteractiveElement as _, gpui_component::tooltip::Tooltip,
                    };
                    let label = format!(
                        "{} · {}",
                        gui::GUI_WORKSPACE_ATTENTION.text(locale),
                        summary.unhealthy
                    );
                    line.child(
                        row(cx)
                            .id("project-health")
                            .items_center()
                            .gap_1()
                            .flex_shrink_0()
                            .text_color(color(palette, ColorToken::StatusError))
                            .child(
                                Icon::default()
                                    .path("icons/triangle-alert.svg")
                                    .size(px(15.)),
                            )
                            .child(summary.unhealthy.to_string())
                            .tooltip(move |window, cx| {
                                Tooltip::new(label.clone()).build(window, cx)
                            }),
                    )
                }),
        )
}

pub(super) fn collapsed_card(
    key: &GroupKey,
    count: usize,
    running: usize,
    unhealthy: usize,
    presentation: &RowPresentation,
    cx: &App,
) -> Div {
    let RowPresentation {
        palette, locale, ..
    } = *presentation;
    let project = key.1.as_deref();
    let label = project
        .map(isolate_technical_text)
        .unwrap_or_else(|| gui::GUI_DESKTOP_STANDALONE.text(locale).into());
    let view = presentation.view.downgrade();
    let group = key.clone();
    let expand = gui::GUI_DESKTOP_EXPAND_GROUP.text(locale);
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded(px(16.))
        .bg(color(palette, ColorToken::WorkspaceRail))
        .justify_center()
        .child(
            row(cx)
                .items_center()
                .gap_2()
                .child(project_tile(palette, project, presentation.density, None))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label.clone()),
                )
                .child(
                    Button::new((ElementId::from("expand-card"), label.clone()))
                        .ghost()
                        .icon(IconName::ChevronRight)
                        .tooltip(expand)
                        .accessibility_label(format!("{expand} {label}"))
                        .on_click(move |_, _, cx| {
                            let _ = view.update(cx, |v, cx| {
                                Rc::make_mut(&mut v.collapsed).remove(&group);
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(running_ratio(running, count, locale))
        .when(unhealthy > 0, |el| {
            el.child(project_warning(unhealthy, palette, locale, cx))
        })
}
