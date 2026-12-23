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
        .outline()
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
        .text_size(ui_size(if locale == Locale::Arabic { 13. } else { 12. }))
        .child(
            div()
                .size(px(7.))
                .rounded_full()
                .flex_shrink_0()
                .bg(color(palette, tint)),
        )
        .child(label);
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
