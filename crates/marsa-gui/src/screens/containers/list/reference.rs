//! Review-specific table contributions. Commands still resolve an endpoint and
//! full ID through ContainerView. Never use a short display ID as a target.
use super::*;
use crate::screens::containers::Tab;
use marsa_ui::{
    gpui::{ClipboardItem, WeakEntity},
    gpui_component::menu::PopupMenu,
};

pub(super) fn density_control(locale: Locale, density: Density) -> Button {
    let (label, icon) = if density == Density::Compact {
        (gui::GUI_WORKSPACE_COMFORTABLE, "icons/rows-2.svg")
    } else {
        (gui::GUI_WORKSPACE_COMPACT, "icons/rows-3.svg")
    };
    Button::new("resource-density")
        .ghost()
        .rounded(px(16.))
        .size(px(36.))
        .p_0()
        .icon(Icon::default().path(icon))
        .accessibility_label(label.text(locale))
        .tooltip(label.text(locale))
        .on_click(move |_, _, cx| workspace::set_density(density.toggle(), cx))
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
    if workspace::columns(cx).0.design == WorkspaceDesign::Studio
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
        if layout.state < 180 && density != Density::Compact {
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
pub(super) fn project_meter(count: usize, running: usize, palette: Palette, cx: &App) -> Div {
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
    locale: Locale,
    cx: &Context<ContainerView>,
) -> impl IntoElement + use<> {
    let view = cx.entity().downgrade();
    let (_, _, title, icon) = CONTAINER_VIEW_OPTIONS
        .iter()
        .find(|v| v.0 == mode)
        .copied()
        .unwrap_or(CONTAINER_VIEW_OPTIONS[0]);
    Button::new(("container-view", locale as usize))
        .ghost()
        .rounded(px(16.))
        .h(px(36.))
        .px_2()
        .accessibility_label(title.text(locale))
        .tooltip(title.text(locale))
        .child(
            row(cx)
                .items_center()
                .gap_2()
                .child(Icon::default().path(icon).size(px(17.)))
                .child(Icon::new(IconName::ChevronDown).size(px(14.))),
        )
        .dropdown_menu(move |menu, _, _| {
            CONTAINER_VIEW_OPTIONS
                .into_iter()
                .fold(menu, |menu, (target, _, label, icon)| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(label.text(locale))
                            .icon(Icon::default().path(icon))
                            .checked(target == mode)
                            .on_click(move |_, _, cx| {
                                let _ = view.update(cx, |v, cx| {
                                    v.mode = target;
                                    cx.notify();
                                });
                            }),
                    )
                })
        })
}

pub(super) fn project_filter(
    active: Option<&str>,
    projects: Rc<BTreeSet<String>>,
    query: String,
    locale: Locale,
    narrow: bool,
    cx: &Context<ContainerView>,
) -> impl IntoElement + use<> {
    let view = cx.entity().downgrade();
    let all = gui::GUI_WORKSPACE_PROJECTS.text(locale);
    let label = active
        .map(isolate_technical_text)
        .unwrap_or_else(|| all.into());
    let active = active.map(str::to_owned);
    Button::new(("container-project", locale as usize))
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
    card: bool,
) -> Div {
    let [tile, ink, _] = palette.project_mark(project).map(Hsla::from);
    let size = match (density, card) {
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
                .path(if card {
                    "icons/box.svg"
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
        .child(
            row(cx)
                .items_center()
                .gap_2()
                .child(div().truncate().child(isolate_technical_text(name)))
                .children(
                    (summary.unhealthy > 0)
                        .then(|| project_warning(summary.unhealthy, palette, locale, cx)),
                ),
        )
        .child(div().text_size(ui_size(12.)).child(running_ratio(
            summary.running,
            summary.count,
            locale,
        )))
}
