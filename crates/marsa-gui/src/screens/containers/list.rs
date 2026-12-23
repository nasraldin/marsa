//! Searchable, virtualized container table and selection controls.

use crate::screens::{
    common::message,
    workspace::{self, PREVIEW},
};
use marsa_ui::{
    gpui::{FontWeight, prelude::FluentBuilder as _},
    tokens::workspace::{Columns, Density},
};
mod lifecycle;
mod reference;
use marsa_ui::{gpui::Hsla, preferences::WorkspaceDesign};

use marsa_ui::gpui_component::scroll::ScrollableElement as _;
use marsa_ui::{gui_keys as gui, tokens::typography::ui_size};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::{IpAddr, SocketAddr},
    rc::Rc,
    sync::{Arc, Weak},
    time::{SystemTime, UNIX_EPOCH},
};

use marsa_client::docker::{ContainerAction, ContainerId, ContainerSummary};
use marsa_ui::{
    ColorToken, Locale, Palette,
    direction::{LogicalStyle as _, isolate_technical_text, row},
    gpui::{
        AnyElement, App, Context, Div, ElementId, InteractiveElement as _, IntoElement,
        ParentElement as _, SharedString, Styled as _, Window, div, px, uniform_list,
    },
    gpui_component::{
        Disableable as _, Icon, IconName, Side, Sizable as _,
        button::{Button, ButtonVariants as _},
        checkbox::Checkbox,
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    tokens::{scale::Space, typography::Role},
};

use crate::screens::{
    common::{ScreenContext, copy, label, resource_input},
    table::view_mode_rail,
};

use super::{
    ContainerTarget, ContainerView, StatusFilter, action_label, color, eligible, name, state_label,
    states,
};

const ROW_HEIGHT: f32 = 43.;
const REMOVE_ICON: &str = "icons/trash.svg";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum ViewMode {
    #[default]
    Table,
    List,
    Cards,
    Tree,
}

const CONTAINER_VIEW_OPTIONS: [(ViewMode, &str, marsa_ui::TextKey, &str); 4] = [
    (
        ViewMode::Table,
        "grouped-table",
        gui::GUI_DESKTOP_GROUPED_TABLE,
        "icons/table-2.svg",
    ),
    (
        ViewMode::List,
        "flat-list",
        gui::GUI_DESKTOP_LIST,
        "icons/list.svg",
    ),
    (
        ViewMode::Cards,
        "cards",
        gui::GUI_DESKTOP_CARDS,
        "icons/layout-grid.svg",
    ),
    (
        ViewMode::Tree,
        "project-tree",
        gui::GUI_DESKTOP_PROJECT_TREE,
        "icons/git-fork.svg",
    ),
];

pub(super) type GroupKey = (Option<String>, Option<String>);

#[derive(Clone)]
struct RowSource {
    key: String,
    badge: SharedString,
    endpoint: marsa_client::docker::ExternalEndpoint,
}

// One immutable inventory reference per endpoint-local project. Both
// cards and group headers read the counts from the same pre-filter pass.
struct ProjectSnapshot {
    source: Arc<BTreeMap<ContainerId, ContainerSummary>>,
    count: usize,
    running: usize,
    unhealthy: usize,
}

struct Entry<'a> {
    item: &'a ContainerSummary,
    project: &'a ProjectSnapshot,
}

#[derive(Clone)]
enum TableRow {
    Group {
        key: GroupKey,
        count: usize,
        matched: usize,
        running: usize,
        unhealthy: usize,
        source: Option<Arc<RowSource>>,
    },
    Container(ContainerId, Rc<ProjectSnapshot>),
    External(ContainerId, Rc<ProjectSnapshot>, Arc<RowSource>),
}

const BULK_ACTIONS: [(ContainerAction, IconName); 3] = [
    (ContainerAction::Start, IconName::Play),
    (ContainerAction::Stop, IconName::Square),
    (ContainerAction::Restart, IconName::RefreshCw),
];

#[derive(Clone, Copy, Default)]
struct SelectionSummary {
    all: bool,
    some: bool,
    hidden: usize,
    enabled: [bool; BULK_ACTIONS.len()],
}

// The view owns a single projection. Inventory and environment changes retire
// it at publication. Rendering only looks up controls for the requested range.
pub(super) struct Projection {
    totals: lifecycle::Totals,
    query: String,
    project: Option<String>,
    filter: StatusFilter,
    mode: ViewMode,
    descending: bool,
    collapsed: BTreeSet<GroupKey>,
    environment: super::Environment,
    // Action replies also publish rows via Arc::make_mut, bypassing the
    // environment observer. A weak identity detaches on either copy or edit.
    external: Option<Weak<[Arc<super::ExternalWorkspace>]>>,
    rows: Rc<Vec<TableRow>>,
    projects: Rc<BTreeSet<String>>,
    groups: Rc<Vec<GroupKey>>,
    has_local: bool,
    selection: std::rc::Weak<BTreeSet<ContainerId>>,
    summary: SelectionSummary,
    total: usize,
    local_status: Option<states::TableState>,
    status: states::TableState,
}

impl Projection {
    pub(super) fn has_search(&self) -> bool {
        self.status.can_create()
    }

    fn selection_summary(&mut self, view: &ContainerView) -> SelectionSummary {
        // A new projection invalidates eligibility after an inventory change.
        // Rc::make_mut detaches this weak identity on in-place edits too.
        if view.selected.is_empty() {
            return SelectionSummary::default();
        }
        let selection = Rc::downgrade(&view.selected);
        if !self.selection.ptr_eq(&selection) {
            let mut visible = self.rows.iter().filter_map(local_id);
            let filtered = PREVIEW
                && (!self.query.is_empty()
                    || self.filter != StatusFilter::All
                    || self.project.is_some()
                    || !self.collapsed.is_empty());
            // A single pass supplies both tri-state and hidden counts. Stop
            // testing membership once all selected IDs have been found.
            let (all, some, hidden) = if filtered {
                let mut hits = 0;
                let mut all = self.has_local;
                for id in visible {
                    if hits == view.selected.len() {
                        all = false;
                        break;
                    }
                    if view.selected.contains(id) {
                        hits += 1;
                    } else {
                        all = false;
                    }
                }
                (
                    all,
                    !all && hits != 0,
                    view.selected.len().saturating_sub(hits),
                )
            } else {
                let all = self.has_local && visible.clone().all(|id| view.selected.contains(id));
                (all, !all && visible.any(|id| view.selected.contains(id)), 0)
            };
            // Bulk actions include selected containers hidden by a filter.
            let enabled = BULK_ACTIONS.map(|(action, _)| {
                view.selected.iter().any(|id| {
                    view.state
                        .container(id)
                        .is_some_and(|entry| eligible(entry, action))
                })
            });
            self.summary = SelectionSummary {
                all,
                some,
                enabled,
                hidden,
            };
            self.selection = selection;
        }
        self.summary
    }

    fn matches(&self, view: &ContainerView, environment: &super::Environment) -> bool {
        self.query == view.query
            && self.project == view.project
            && self.filter == view.filter
            && self.mode == view.mode
            && self.descending == view.descending
            && self.collapsed == view.collapsed
            && &self.environment == environment
            && self
                .external
                .as_ref()
                .is_none_or(|owner| owner.ptr_eq(&Arc::downgrade(&view.external_inventory)))
            && self.status != states::TableState::Loading
    }

    fn build(view: &ContainerView, filter: &super::Environment) -> Self {
        let mode = view.mode;
        let mut totals = lifecycle::Totals::default();
        let mut projects = BTreeSet::new();
        let mut rows = if filter.includes_marsa() {
            collect_rows(
                view,
                &view.state.containers(),
                None,
                view.state.images().as_ref(),
                &mut projects,
                &mut totals,
            )
        } else {
            Vec::new()
        };
        let local_status = filter
            .includes_marsa()
            .then(|| states::TableState::from(view, !rows.is_empty()));
        if local_status != Some(states::TableState::Rows) {
            rows.clear();
        }
        for (index, inventory) in view.external_inventory.iter().enumerate() {
            if !filter.includes_external(inventory) {
                continue;
            }
            let source = Arc::new(RowSource {
                key: format!("{index}:{}", inventory.source),
                badge: isolate_technical_text(&inventory.source),
                endpoint: inventory.endpoint.clone(),
            });
            rows.extend(collect_rows(
                view,
                &inventory.state.containers(),
                Some(source),
                inventory.state.images().as_ref(),
                &mut projects,
                &mut totals,
            ));
        }
        let grouped = matches!(mode, ViewMode::Table | ViewMode::Tree);
        let status = if !rows.is_empty() {
            states::TableState::Rows
        } else if !filter.includes_marsa()
            && !view
                .external_inventory
                .iter()
                .any(|workspace| workspace.reachable && filter.includes_external(workspace))
        {
            states::TableState::ExternalOffline
        } else if !filter.includes_marsa()
            || (!view.external_inventory.is_empty()
                && (!view.query.is_empty()
                    || view.filter != StatusFilter::All
                    || view.project.is_some()))
        {
            if view.query.is_empty() && view.filter == StatusFilter::All && view.project.is_none() {
                states::TableState::Empty
            } else {
                states::TableState::NoMatches
            }
        } else {
            local_status.unwrap_or(states::TableState::Empty)
        };
        let total = if grouped {
            rows.iter()
                .filter_map(|entry| match entry {
                    TableRow::Group { matched, .. } => Some(matched),
                    TableRow::Container(..) | TableRow::External(..) => None,
                })
                .sum::<usize>()
        } else {
            rows.len()
        };

        let groups = rows
            .iter()
            .filter_map(|entry| match entry {
                TableRow::Group { key, .. } => Some(key.clone()),
                _ => None,
            })
            .collect();
        Self {
            totals,
            query: view.query.clone(),
            project: view.project.clone(),
            filter: view.filter,
            mode,
            descending: view.descending,
            collapsed: view.collapsed.clone(),
            environment: filter.clone(),
            external: (!filter.includes_marsa()).then(|| Arc::downgrade(&view.external_inventory)),
            has_local: filter.includes_marsa() && rows.iter().any(|row| local_id(row).is_some()),
            selection: std::rc::Weak::new(),
            summary: SelectionSummary::default(),
            rows: Rc::new(rows),
            groups: Rc::new(groups),
            projects: Rc::new(projects),
            total,
            local_status,
            status,
        }
    }
}

fn local_id(row: &TableRow) -> Option<&ContainerId> {
    #[cfg(feature = "qualification")]
    super::qualification::SELECTION_VISITS.set(super::qualification::SELECTION_VISITS.get() + 1);
    match row {
        TableRow::Container(id, _) => Some(id),
        _ => None,
    }
}

pub(super) fn render(
    view: &mut ContainerView,
    window: &Window,
    cx: &mut Context<ContainerView>,
) -> AnyElement {
    let filter = view.environment.read(cx);
    let mut projection = view
        .projection
        .take()
        .filter(|p| p.matches(view, filter))
        .unwrap_or_else(|| Projection::build(view, filter));
    let totals = projection.totals;
    let rows = projection.rows.clone();
    let groups = projection.groups.clone();
    let projects = projection.projects.clone();
    let has_local = projection.has_local;
    let summary = projection.selection_summary(view);
    let (local_status, status, total) =
        (projection.local_status, projection.status, projection.total);
    view.projection = Some(projection);
    let screen = view.screen();
    let locale = screen.locale;
    let palette = screen.palette;
    let mode = view.mode;
    let density = workspace::density(cx);
    let (options, docked) = workspace::columns(cx);
    let available = f32::from(window.viewport_size().width) - if docked { 368. } else { 0. };
    let overview = PREVIEW
        && options.design == WorkspaceDesign::Lagoon
        && available >= if options.collapsed { 1320. } else { 1580. }
        && !matches!(
            screen.display.ui_font_size,
            marsa_ui::preferences::UiFontSize::Large
                | marsa_ui::preferences::UiFontSize::ExtraLarge
        )
        && window.viewport_size().height >= px(720.)
        && status == states::TableState::Rows
        && !options.show_id
        && !docked;
    let studio = PREVIEW && options.design == WorkspaceDesign::Studio;
    let tabs = studio
        && available >= 1160.
        && !matches!(
            screen.display.ui_font_size,
            marsa_ui::preferences::UiFontSize::Large
                | marsa_ui::preferences::UiFontSize::ExtraLarge
        );
    let mut layout = Columns::for_width(available, density);
    if overview && available < 1420. {
        layout.state = 164;
    }
    if PREVIEW {
        layout.age &= options.show_age;
        layout.ports = options.show_ports;
        layout.id &= options.show_id;
    }
    if PREVIEW
        && matches!(
            screen.display.ui_font_size,
            marsa_ui::preferences::UiFontSize::Large
                | marsa_ui::preferences::UiFontSize::ExtraLarge
        )
    {
        layout.id = false;
    }
    let compact = !layout.age;
    let stacked =
        PREVIEW && available < 1110. && mode == ViewMode::Table && density != Density::Compact;
    let card_columns = if compact { 2 } else { 3 };
    let entity = cx.entity();
    let item_count = if mode == ViewMode::Cards {
        rows.len().div_ceil(card_columns)
    } else {
        rows.len()
    };

    let loaded = status == states::TableState::Rows;
    let create = || {
        Button::new("new-container")
            .primary()
            .h(px(Space::S36.pixels()))
            .when(PREVIEW, |b| b.rounded(px(21.)).h(px(40.)).px_4())
            .icon(IconName::Plus)
            .label(gui::GUI_DESKTOP_NEW_CONTAINER.text(locale))
            .disabled(
                (view.services.is_none() && !(PREVIEW && cfg!(feature = "qualification")))
                    || !(local_status.is_some_and(states::TableState::can_create)
                        || !filter.includes_marsa()
                            && view.external_inventory.iter().any(|workspace| {
                                workspace.reachable && filter.includes_external(workspace)
                            })),
            )
            .on_click(cx.listener(|view, _, window, cx| super::create::open(view, window, cx)))
    };
    let toolbar = status.can_create().then(|| {
        let filter_view = entity.downgrade();
        let current = view.filter;
        let filter_label = if (tabs || overview) && current == StatusFilter::All {
            gui::GUI_WORKSPACE_FILTERS.text(locale)
        } else {
            current.label(locale)
        };
        let filters = row(cx)
            .items_center()
            .flex_wrap()
            .gap_2()
            .children(view.input.as_ref().map(|input| {
                div()
                    .w(px(if PREVIEW && !compact {
                        304.
                    } else if PREVIEW {
                        190.
                    } else {
                        224.
                    }))
                    .child(
                        resource_input(input)
                            .when(PREVIEW, |i| {
                                i.bg(color(palette, ColorToken::WorkspaceRail))
                                    .rounded(px(18.))
                                    .border_0()
                            })
                            .cleanable(true)
                            .prefix(IconName::Search)
                            .aria_label(gui::GUI_DESKTOP_SEARCH_CONTAINERS.text(locale)),
                    )
            }))
            .child(
                Button::new(if PREVIEW {
                    ElementId::from(("state-filter", locale as usize))
                } else {
                    ElementId::from("state-filter")
                })
                .outline()
                .when(PREVIEW, |b| b.ghost().rounded(px(18.)))
                .h(px(Space::S36.pixels()))
                .child(
                    row(cx)
                        .gap_2()
                        .child(filter_label)
                        .child(Icon::new(IconName::ChevronDown).size(px(14.))),
                )
                .accessibility_label(filter_label)
                .dropdown_menu(move |menu, _, _| {
                    let menu = menu.check_side(Side::Right);
                    StatusFilter::ALL.into_iter().fold(menu, |menu, filter| {
                        let weak = filter_view.clone();
                        let (icon, tint) = filter.icon();
                        menu.item(
                            PopupMenuItem::new(filter.label(locale))
                                .icon(Icon::default().path(icon).text_color(color(palette, tint)))
                                .checked(filter == current)
                                .on_click(move |_, _, cx| {
                                    let _ = weak.update(cx, |view, cx| {
                                        view.set_status_filter(filter, cx);
                                    });
                                }),
                        )
                    })
                }),
            )
            .when(
                PREVIEW && (view.project.is_some() || !projects.is_empty()),
                |f| {
                    f.child(reference::project_filter(
                        view.project.as_deref(),
                        projects.clone(),
                        view.query.clone(),
                        locale,
                        available < 1190.,
                        cx,
                    ))
                },
            )
            .children((!PREVIEW).then(|| {
                screen
                    .typography(Role::Small)
                    .apply(div())
                    .text_color(color(palette, ColorToken::TextMuted))
                    .child(container_count(total, locale))
            }));
        let actions = row(cx)
            .items_center()
            .flex_wrap()
            .gap_2()
            .children(status.shows_view_modes().then(|| {
                let mode_view = entity.downgrade();
                row(cx)
                    .gap_2()
                    .when(PREVIEW, |r| r.child(reference::mode_menu(mode, locale, cx)))
                    .children((!PREVIEW).then(|| {
                        view_mode_rail(mode, &CONTAINER_VIEW_OPTIONS, &screen, move |target, cx| {
                            let _ = mode_view.update(cx, |view, cx| {
                                view.mode = target;
                                cx.notify();
                            });
                        })
                    }))
                    .children(
                        (!groups.is_empty())
                            .then(|| group_toggle(groups, &view.collapsed, locale, cx)),
                    )
            }))
            .when(PREVIEW && loaded, |a| {
                a.child(reference::density_control(locale, density))
            })
            .children((!PREVIEW).then(create));
        row(cx)
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_3()
            .flex_shrink_0()
            .child(filters)
            .child(actions)
    });

    let selected_actions = (loaded || (PREVIEW && status == states::TableState::NoMatches))
        && !view.selected.is_empty();
    let header = if PREVIEW {
        let actions = if selected_actions {
            bulk_toolbar(view, summary, &screen, cx)
        } else {
            row(cx).children(status.can_create().then(create))
        };
        workspace::page_header(
            &screen,
            gui::GUI_DESKTOP_CONTAINERS.text(locale),
            status.can_create().then_some(total),
            actions,
        )
    } else {
        row(cx)
            .w_full()
            .items_center()
            .gap_2()
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_start(cx)
                    .child(
                        screen
                            .typography(Role::Title)
                            .apply(div())
                            .child(message(locale, gui::GUI_DESKTOP_CONTAINERS)),
                    )
                    .child(
                        screen
                            .typography(Role::Small)
                            .apply(div())
                            .text_color(color(palette, ColorToken::TextMuted))
                            .child(states::subtitle(status, locale)),
                    ),
            )
            .child(
                Button::new("open-container-global-search")
                    .ghost()
                    .size(px(36.))
                    .p_0()
                    .bg(color(palette, ColorToken::GlassControl))
                    .icon(IconName::Search)
                    .accessibility_label(gui::GUI_DESKTOP_SEARCH_COMMANDS.text(locale))
                    .tooltip(gui::GUI_DESKTOP_SEARCH_K.text(locale))
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(crate::desktop::OpenCommandPalette), cx);
                    }),
            )
    };

    let body = div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .gap_3()
        .when(PREVIEW && options.design == WorkspaceDesign::Tide, |b| {
            b.gap_2()
        })
        .child(header)
        .children((tabs && status.can_create()).then(|| totals.controls(view, false, cx)))
        .children(toolbar)
        .children((!PREVIEW && selected_actions).then(|| bulk_toolbar(view, summary, &screen, cx)));

    if !loaded {
        return body
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(states::render(view, status, &screen, cx)),
            )
            .into_any_element();
    }

    let selected = view.selected.clone();
    let select_rows = rows.clone();
    let columns = cell_row(palette, cx)
        .flex_shrink_0()
        .bg(color(
            palette,
            if PREVIEW {
                ColorToken::Workspace
            } else {
                ColorToken::BgSubtle
            },
        ))
        .when(PREVIEW, |row| {
            row.h(px(38.)).font_weight(FontWeight::MEDIUM)
        })
        .text_color(color(palette, ColorToken::TextMuted))
        .child(
            div().w(px(28.)).child(
                Checkbox::new("select-visible")
                    .disabled(!has_local)
                    .accessibility_label(message(
                        screen.locale,
                        gui::GUI_DESKTOP_SELECT_VISIBLE_CONTAINERS,
                    ))
                    .checked(summary.all)
                    .indeterminate(summary.some)
                    .on_click(cx.listener(move |view, checked, _, cx| {
                        view.selection_anchor = None;
                        let selected = Rc::make_mut(&mut view.selected);
                        for id in select_rows.iter().filter_map(local_id) {
                            if *checked {
                                selected.insert(id.clone());
                            } else {
                                selected.remove(id);
                            }
                        }
                        cx.notify();
                    })),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(PREVIEW, |cell| {
                    cell.flex()
                        .flex_col()
                        .when(locale == Locale::Arabic, |c| c.items_end())
                        .when(locale == Locale::EnglishUs, |c| c.items_start())
                })
                .child(
                    Button::new("sort-container-names")
                        .ghost()
                        .small()
                        .when(PREVIEW, |b| b.compact().p_0())
                        .label(message(screen.locale, gui::GUI_DESKTOP_NAME))
                        .icon(if view.descending {
                            IconName::ArrowDown
                        } else {
                            IconName::ArrowUp
                        })
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.descending = !view.descending;
                            cx.notify();
                        })),
                ),
        )
        .when(!stacked, |r| {
            r.child(column(message(screen.locale, gui::GUI_DESKTOP_IMAGE)))
        })
        .children(
            (PREVIEW && layout.id)
                .then(|| fixed_column(108., message(locale, gui::GUI_WORKSPACE_ID))),
        )
        .child(fixed_column(
            if PREVIEW { layout.state.into() } else { 120. },
            message(screen.locale, gui::GUI_DESKTOP_STATE),
        ))
        .children(
            layout
                .ports
                .then(|| fixed_column(112., message(screen.locale, gui::GUI_DESKTOP_PORTS))),
        )
        .children(
            (!compact).then(|| fixed_column(78., message(screen.locale, gui::GUI_DESKTOP_AGE))),
        )
        .child(div().w(px(80.)).flex_shrink_0().when(PREVIEW, |cell| {
            cell.text_center()
                .child(gui::GUI_DESKTOP_ACTIONS.text(locale))
        }));

    // Badges only when multiple environments are mixed in this list.
    let show_sources = {
        let external = view
            .external_inventory
            .iter()
            .filter(|inventory| filter.includes_external(inventory))
            .count();
        external + usize::from(filter.includes_marsa()) > 1
    };
    let local_source = show_sources.then(|| SharedString::from("Marsa"));
    let presentation = RowPresentation {
        palette,
        locale,
        mode,
        compact,
        layout,
        density,
        stacked,
        view: entity,
    };
    let busy = view.command_pending;
    let collapsed = view.collapsed.clone();
    let items = uniform_list("containers-table", item_count, move |range, _, cx| {
        #[cfg(feature = "qualification")]
        crate::screens::containers::qualification::count_rows(range.len());
        if mode == ViewMode::Cards {
            return range
                .map(|index| {
                    let start = card_columns * index;
                    let entries = rows.iter().skip(start).take(card_columns);
                    let mut cards = row(cx)
                        .h(px(if !PREVIEW {
                            150.
                        } else if density == Density::Compact {
                            158.
                        } else {
                            192.
                        }))
                        .w_full()
                        .gap_3()
                        .when(studio && PREVIEW, |el| el.pt_3().px_2())
                        .pb_3();
                    let mut count = 0;
                    for row in entries {
                        if let Some(card) = render_entry(
                            row,
                            &selected,
                            busy,
                            local_source.as_ref(),
                            &presentation,
                            cx,
                        ) {
                            cards = cards.child(card);
                            count += 1;
                        }
                    }
                    cards
                        .children((count..card_columns).map(|_| div().flex_1()))
                        .into_any_element()
                })
                .collect();
        }
        range
            .filter_map(|index| rows.get(index))
            .map(|entry| match entry {
                TableRow::Group {
                    key,
                    count,
                    running,
                    unhealthy,
                    source,
                    ..
                } => group_row(
                    key,
                    (*count, *running, *unhealthy),
                    show_sources
                        .then(|| {
                            source
                                .as_ref()
                                .map(|source| &source.badge)
                                .or(local_source.as_ref())
                        })
                        .flatten(),
                    collapsed.contains(key),
                    &presentation,
                    cx,
                )
                .into_any_element(),
                entry => render_entry(
                    entry,
                    &selected,
                    busy,
                    local_source.as_ref(),
                    &presentation,
                    cx,
                )
                .unwrap_or_else(|| div().into_any_element()),
            })
            .collect()
    })
    .track_scroll(&view.list_scroll)
    .flex_1()
    .min_h_0();
    let items = div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(items)
        .vertical_scrollbar(&view.list_scroll);
    let table = div().flex().flex_col().flex_1().min_h_0().overflow_hidden();
    let table = if mode == ViewMode::Table {
        table
            .when(!PREVIEW, |table| {
                table
                    .rounded_lg()
                    .border_1()
                    .border_color(color(palette, ColorToken::BorderSubtle))
                    .bg(color(palette, ColorToken::BgElevated))
            })
            .child(columns)
    } else {
        table
    };
    let body = body.child(table.child(items));
    if overview {
        row(cx)
            .size_full()
            .gap_5()
            .items_start()
            .child(body.flex_1().min_w_0())
            .child(totals.controls(view, true, cx))
            .into_any_element()
    } else {
        body.into_any_element()
    }
}

#[derive(Default)]
struct ProjectRows<'a> {
    matches: Vec<&'a ContainerSummary>,
    totals: lifecycle::Totals,
}

fn collect_rows(
    view: &ContainerView,
    source: &Arc<BTreeMap<ContainerId, ContainerSummary>>,
    engine: Option<Arc<RowSource>>,
    images: &BTreeMap<String, marsa_client::docker::ImageSummary>,
    choices: &mut BTreeSet<String>,
    totals: &mut lifecycle::Totals,
) -> Vec<TableRow> {
    let mut projects: BTreeMap<Option<&str>, ProjectRows> = BTreeMap::new();
    let tags = (view.filter == StatusFilter::Updates)
        .then(|| marsa_client::docker::image_tag_index(images.values()));
    let mut scratch = String::new();
    for item in source.values() {
        let matched = matches_filter(view, item, tags.as_ref(), &mut scratch);
        if !PREVIEW && !matched {
            continue;
        }
        // Aggregate health before searching. A healthy result can belong to a
        // degraded project. Keep the numerator and denominator endpoint-local.
        let rows = projects.entry(item.compose_project()).or_default();
        if PREVIEW {
            rows.totals.add(item);
        }
        if matched {
            rows.matches.push(item);
        }
    }
    if PREVIEW {
        // Sum the small project counters before dropping filtered groups.
        // Parsing a Docker status suffix twice adds up on a large inventory.
        for group in projects.values() {
            totals.merge(group.totals);
        }
        choices.extend(projects.keys().flatten().map(|s| s.to_string()));
    }
    projects.retain(|_, group| !group.matches.is_empty());
    // Named Compose projects precede the standalone group.
    let standalone = projects.remove(&None);
    let grouped = matches!(view.mode, ViewMode::Table | ViewMode::Tree);
    projects
        .into_iter()
        .chain(standalone.map(|entries| (None, entries)))
        .flat_map(|(project, group)| {
            let mut items = group.matches;
            let heading = grouped.then(|| TableRow::Group {
                key: (
                    engine.as_ref().map(|source| source.key.clone()),
                    project.map(str::to_owned),
                ),
                matched: items.len(),
                count: if PREVIEW && project.is_some() {
                    group.totals.total()
                } else {
                    items.len()
                },
                unhealthy: group.totals.unhealthy,
                running: group.totals.running(),
                source: engine.clone(),
            });
            if matches!(&heading, Some(TableRow::Group { key, .. }) if view.collapsed.contains(key))
            {
                items.clear();
            } else {
                items.sort_unstable_by(|a, b| {
                    let order = name(a).cmp(name(b)).then_with(|| a.id.cmp(&b.id));
                    if view.descending {
                        order.reverse()
                    } else {
                        order
                    }
                });
            }
            let engine = engine.clone();
            let snapshot = Rc::new(ProjectSnapshot {
                source: Arc::clone(source),
                count: group.totals.total(),
                running: group.totals.running(),
                unhealthy: group.totals.unhealthy,
            });
            let entries = items.into_iter().map(move |item| match &engine {
                Some(engine) => {
                    TableRow::External(item.id.clone(), Rc::clone(&snapshot), engine.clone())
                }
                None => TableRow::Container(item.id.clone(), Rc::clone(&snapshot)),
            });
            heading.into_iter().chain(entries)
        })
        .collect()
}

fn matches_filter(
    view: &ContainerView,
    item: &ContainerSummary,
    tags: Option<&BTreeMap<&str, &str>>,
    scratch: &mut String,
) -> bool {
    if let Some(project) = &view.project
        && item.compose_project() != Some(project.as_str())
    {
        return false;
    }
    let status_ok = match view.filter {
        StatusFilter::Updates => {
            // Remote digest comparisons are already in Overview. Local tag
            // ownership only needs the borrowed index, once per endpoint.
            let local = tags.is_some_and(|tags| {
                marsa_client::docker::container_needs_update(item, &[], tags, &Default::default())
            });
            local || view.overview_outdated_containers.contains(&item.id)
        }
        filter => filter.accepts(item),
    };
    // Reuse one buffer across ASCII names, images and project labels.
    // Preserve Unicode lowercasing for mixed-script technical values.
    let mut contains = |text: &str| {
        if !PREVIEW || !text.is_ascii() {
            return text.to_lowercase().contains(&view.query);
        }
        scratch.clear();
        scratch.push_str(text);
        scratch.make_ascii_lowercase();
        scratch.contains(&view.query)
    };
    status_ok
        && (view.query.is_empty()
            || contains(name(item))
            || contains(&item.image)
            || item.id.as_str().contains(&view.query)
            || item.compose_project().is_some_and(contains))
}

struct RowPresentation {
    palette: Palette,
    locale: Locale,
    mode: ViewMode,
    compact: bool,
    layout: Columns,
    density: Density,
    stacked: bool,
    view: marsa_ui::gpui::Entity<ContainerView>,
}

fn render_entry(
    row: &TableRow,
    selected: &std::collections::BTreeSet<ContainerId>,
    busy: bool,
    local_source: Option<&SharedString>,
    presentation: &RowPresentation,
    cx: &App,
) -> Option<AnyElement> {
    let (entry, source, local, target) = match row {
        TableRow::Container(id, snapshot) => (
            Entry {
                item: snapshot.source.get(id)?,
                project: snapshot,
            },
            local_source,
            Some(selected.contains(id)),
            ContainerTarget::Marsa(id.clone()),
        ),
        TableRow::External(id, snapshot, engine) => (
            Entry {
                item: snapshot.source.get(id)?,
                project: snapshot,
            },
            local_source.is_some().then_some(&engine.badge),
            None,
            ContainerTarget::External {
                id: id.clone(),
                endpoint: engine.endpoint.clone(),
            },
        ),
        TableRow::Group { .. } => return None,
    };
    Some(container_row(
        entry,
        target,
        source,
        local,
        busy,
        presentation,
        cx,
    ))
}

fn cell_row(palette: Palette, cx: &App) -> Div {
    row(cx)
        .w_full()
        .h(px(if PREVIEW {
            workspace::density(cx).row()
        } else {
            ROW_HEIGHT
        }))
        .px_3()
        .gap_2()
        .items_center()
        .text_size(ui_size(if PREVIEW { 13. } else { 12. }))
        .text_start(cx)
        .when(!PREVIEW || workspace::density(cx) != Density::Airy, |r| {
            r.border_b_1()
        })
        .border_color(color(
            palette,
            if PREVIEW {
                ColorToken::WorkspaceRule
            } else {
                ColorToken::BorderSubtle
            },
        ))
}

fn container_count(count: usize, locale: Locale) -> String {
    match locale {
        Locale::EnglishUs if count == 1 => "1 container".into(),
        Locale::Arabic if count == 1 => "حاوية واحدة".into(),
        Locale::Arabic if count == 2 => "حاويتان".into(),
        Locale::Arabic if (3..=10).contains(&count) => format!("{count} حاويات"),
        Locale::Arabic => format!("{count} حاوية"),
        _ => format!("{count} containers"),
    }
}

fn group_row(
    key: &GroupKey,
    (count, running, unhealthy): (usize, usize, usize),
    source: Option<&SharedString>,
    collapsed: bool,
    presentation: &RowPresentation,
    cx: &App,
) -> Div {
    let RowPresentation {
        locale,
        palette,
        mode,
        view,
        ..
    } = presentation;
    let (locale, palette, mode) = (*locale, *palette, *mode);
    let (external, project) = key;
    let project = project.as_deref();
    let group_size = count;
    let design = workspace::columns(cx).0.design;
    let wash = Hsla::from(palette.project_mark(project)[2]);
    let count = if PREVIEW && project.is_some() {
        reference::running_ratio(running, count, locale)
    } else {
        container_count(count, locale)
    };
    let group = key.clone();
    let id = (
        ElementId::from(SharedString::from(
            external.as_deref().unwrap_or("marsa-group").to_owned(),
        )),
        SharedString::from(
            project.map_or_else(|| "standalone".into(), |name| format!("project:{name}")),
        ),
    );
    let weak = view.downgrade();
    cell_row(palette, cx)
        .bg(color(
            palette,
            if PREVIEW {
                ColorToken::WorkspaceRail
            } else {
                ColorToken::BgSubtle
            },
        ))
        .when(PREVIEW, |r| {
            r.font_weight(FontWeight::SEMIBOLD)
                .text_size(ui_size(16.))
                .bg(if design == WorkspaceDesign::Tide {
                    wash
                } else {
                    color(palette, ColorToken::Workspace)
                })
                .border_0()
        })
        .rounded(px(if PREVIEW || mode == ViewMode::Tree {
            8.
        } else {
            0.
        }))
        .child(
            Button::new(id)
                .ghost()
                .small()
                .compact()
                .icon(if collapsed {
                    IconName::ChevronRight
                } else {
                    IconName::ChevronDown
                })
                .accessibility_label(if collapsed {
                    gui::GUI_DESKTOP_EXPAND_GROUP.text(locale)
                } else {
                    gui::GUI_DESKTOP_COLLAPSE_GROUP.text(locale)
                })
                .on_click(move |_, _, cx| {
                    let _ = weak.update(cx, |view, cx| {
                        if !view.collapsed.remove(&group) {
                            view.collapsed.insert(group.clone());
                        }
                        cx.notify();
                    });
                }),
        )
        .when(PREVIEW, |line| {
            line.child(reference::project_tile(
                palette,
                project,
                presentation.density,
                false,
            ))
        })
        .when(!PREVIEW, |line| {
            line.child(
                Icon::empty()
                    .path(if project.is_none() && mode == ViewMode::Tree {
                        "icons/box.svg"
                    } else {
                        "icons/panels-top-left.svg"
                    })
                    .small(),
            )
        })
        .child(
            div().min_w_0().truncate().child(
                project
                    .map(isolate_technical_text)
                    .unwrap_or_else(|| gui::GUI_DESKTOP_STANDALONE.text(locale).into()),
            ),
        )
        .when(
            PREVIEW
                && design == WorkspaceDesign::Tide
                && project.is_some()
                && presentation.density == Density::Comfortable,
            |line| line.child(reference::project_meter(group_size, running, palette, cx)),
        )
        .children(source.map(|source| {
            crate::screens::external_inventory::source_badge(palette, source.clone())
        }))
        .child(
            div()
                .text_color(color(palette, ColorToken::TextMuted))
                .when(PREVIEW, |s| {
                    s.font_weight(FontWeight::NORMAL).text_size(ui_size(12.))
                })
                .child(count),
        )
        .when(PREVIEW && unhealthy > 0, |line| {
            line.child(div().flex_1())
                .child(reference::project_warning(unhealthy, palette, locale, cx))
        })
}

fn container_row(
    Entry {
        item: entry,
        project: summary,
    }: Entry<'_>,
    target: ContainerTarget,
    source: Option<&SharedString>,
    local: Option<bool>,
    busy: bool,
    presentation: &RowPresentation,
    cx: &App,
) -> AnyElement {
    let RowPresentation {
        palette,
        locale,
        mode,
        view,
        ..
    } = presentation;
    let (palette, locale, mode) = (*palette, *locale, *mode);
    let checked = local.unwrap_or_default();
    let id = entry.id.clone();
    let check_view = view.downgrade();
    let check_id = id.clone();
    let detail_view = view.downgrade();
    let detail_target = target.clone();
    let menu_view = view.downgrade();
    let menu_target = target.clone();
    let action = if eligible(entry, ContainerAction::Stop) {
        ContainerAction::Stop
    } else {
        ContainerAction::Start
    };
    let can_start = eligible(entry, ContainerAction::Start);
    let can_stop = eligible(entry, ContainerAction::Stop);
    let can_restart = eligible(entry, ContainerAction::Restart);
    let row_background = if checked {
        ColorToken::AccentSubtle
    } else if PREVIEW {
        ColorToken::Workspace
    } else {
        ColorToken::BgElevated
    };
    let check = local.map(|_| {
        Checkbox::new((
            ElementId::from("select-container"),
            SharedString::from(id.as_str().to_owned()),
        ))
        .checked(checked)
        .when(PREVIEW, |b| {
            b.tooltip(gui::GUI_WORKSPACE_SELECT_RANGE.text(locale))
        })
        .accessibility_label(format!(
            "{} {}",
            gui::GUI_DESKTOP_SELECT.text(locale),
            name(entry)
        ))
        .on_click(move |selected, window, cx| {
            let _ = check_view.update(cx, |view, cx| {
                if PREVIEW {
                    view.select_row(check_id.clone(), *selected, window.modifiers().shift);
                } else if *selected {
                    Rc::make_mut(&mut view.selected).insert(check_id.clone());
                } else {
                    Rc::make_mut(&mut view.selected).remove(&check_id);
                }
                cx.notify();
            });
        })
    });
    let name_button = Button::new((
        ElementId::from(if local.is_some() {
            "container-details"
        } else {
            "external-details"
        }),
        SharedString::from(id.as_str().to_owned()),
    ))
    .ghost()
    .small()
    .compact()
    .when(!PREVIEW, |b| b.label(isolate_technical_text(name(entry))))
    .when(PREVIEW, |b| {
        b.w_full()
            .p_0()
            .accessibility_label(name(entry).to_owned())
            .tooltip(isolate_technical_text(name(entry)))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .truncate()
                    .text_start(cx)
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(ui_size(15.))
                    .child(isolate_technical_text(name(entry))),
            )
    })
    .on_click(move |_, _, cx| {
        let _ = detail_view.update(cx, |view, cx| view.open_detail(detail_target.clone(), cx));
    });
    let name_cell = || {
        row(cx)
            .min_w_0()
            .gap_1()
            .child(div().flex_1().min_w_0().truncate().child(name_button))
            .children(source.map(|source| {
                crate::screens::external_inventory::source_badge(palette, source.clone())
            }))
    };
    let menu_name = isolate_technical_text(name(entry));
    let state = entry.state.clone();
    // PopupMenu retains its built content until dismissal. Retire that
    // state when the language or appearance changes while a menu is open.
    let menu_scope = if local.is_some() {
        "container-menu"
    } else {
        "external-container-menu"
    };
    let scope = if PREVIEW {
        ElementId::from((
            menu_scope,
            2 * usize::from(locale == Locale::Arabic) + usize::from(palette.is_dark()),
        ))
    } else {
        ElementId::from(menu_scope)
    };
    let menu_for = move |menu: marsa_ui::gpui_component::menu::PopupMenu| {
        let remove_view = menu_view.clone();
        let remove_target = menu_target.clone();
        let detail_view = menu_view.clone();
        let detail_target = menu_target.clone();
        let first = menu.label(menu_name.clone()).separator().item(
            PopupMenuItem::new(gui::GUI_DESKTOP_OPEN_DETAILS.text(locale))
                .icon(if PREVIEW {
                    IconName::ChevronRight
                } else {
                    IconName::ChevronLeft
                })
                .on_click(move |_, _, cx| {
                    let _ = detail_view
                        .update(cx, |view, cx| view.open_detail(detail_target.clone(), cx));
                }),
        );
        let first = if PREVIEW {
            reference::inspect_menu(first, &menu_view, &menu_target, locale)
        } else {
            first
        };
        let menu = [
            ContainerAction::Start,
            ContainerAction::Stop,
            ContainerAction::Restart,
            ContainerAction::Pause,
            ContainerAction::Unpause,
        ]
        .into_iter()
        .fold(first, |menu, action| {
            let weak = menu_view.clone();
            let target = menu_target.clone();
            let enabled = match action {
                ContainerAction::Start => can_start,
                ContainerAction::Stop => can_stop,
                ContainerAction::Restart => can_restart,
                ContainerAction::Pause => state == "running",
                ContainerAction::Unpause => state == "paused",
            };
            if !enabled {
                return menu;
            }
            let icon = action_icon(action);
            let (en, ar) = action_label(action);
            menu.item(
                PopupMenuItem::new(copy(locale, en, ar))
                    .icon(icon)
                    .disabled(busy)
                    .on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |view, cx| {
                            view.dispatch_target(target.clone(), action, cx)
                        });
                    }),
            )
        });
        let menu = if PREVIEW { menu.separator() } else { menu };
        menu.item(
            PopupMenuItem::element(move |_, _| {
                div()
                    .text_color(color(palette, ColorToken::StatusError))
                    .child(gui::GUI_DESKTOP_CONTAINERS_REMOVE_MENU.text(locale))
            })
            .icon(Icon::empty().path(REMOVE_ICON))
            .disabled(busy)
            .on_click(move |_, window, cx| {
                let _ = remove_view.update(cx, |view, cx| {
                    super::removal::open(
                        view,
                        vec![remove_target.id().clone()],
                        remove_target.endpoint().cloned(),
                        window,
                        cx,
                    )
                });
            }),
        )
    };
    let more = {
        Button::new((scope, SharedString::from(id.as_str().to_owned())))
            .ghost()
            .small()
            .when(PREVIEW, |b| b.size(px(32.)).p_0())
            .icon(IconName::Ellipsis)
            .accessibility_label(if PREVIEW {
                format!(
                    "{} {}",
                    gui::GUI_DESKTOP_CONTAINER_ACTIONS.text(locale),
                    isolate_technical_text(name(entry))
                )
            } else {
                gui::GUI_DESKTOP_CONTAINER_ACTIONS.text(locale).into()
            })
            .tooltip(gui::GUI_DESKTOP_CONTAINER_ACTIONS.text(locale))
            .dropdown_menu({
                let menu_for = menu_for.clone();
                move |menu, _, _| menu_for(menu)
            })
    };
    let public_ip = target.endpoint().and_then(|endpoint| endpoint.public_ip());
    let ports = published_ports(entry, public_ip, palette, locale);
    let lifecycle = action_button(entry, target, action, busy, (locale, palette), view)
        .ghost()
        .when(!PREVIEW, |b| b.bg(color(palette, ColorToken::GlassControl)));
    let image = isolate_technical_text(&entry.image);
    let tiny_image = || {
        div()
            .min_w_0()
            .truncate()
            .font_family("IBM Plex Mono")
            .text_size(ui_size(11.))
            .text_color(color(palette, ColorToken::TextMuted))
            .child(image.clone())
    };
    let pill = if PREVIEW && mode == ViewMode::Table {
        reference::status(entry, presentation, cx)
    } else {
        state_pill(&entry.state, palette, locale, cx)
    };
    let row_id = format!(
        "{}:{}",
        source.map_or("marsa", |source| source.as_ref()),
        id.as_str()
    );
    if mode == ViewMode::Cards && PREVIEW {
        let project = entry.compose_project();
        let wash = Hsla::from(palette.project_mark(project)[2]);
        let design = workspace::columns(cx).0.design;
        let title = row(cx)
            .items_center()
            .gap_2()
            .child(reference::project_tile(
                palette,
                project,
                presentation.density,
                true,
            ))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(name_cell())
                    .child(
                        tiny_image()
                            .text_size(ui_size(12.))
                            .line_height(px(19.))
                            .h(px(19.)),
                    ),
            )
            .children(check);
        return div()
            .id(SharedString::from(row_id))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .justify_between()
            .p_4()
            .rounded(px(20.))
            .bg(if checked {
                color(palette, row_background)
            } else if design == WorkspaceDesign::Studio {
                color(palette, ColorToken::Workspace)
            } else if design == WorkspaceDesign::Tide {
                wash
            } else {
                color(palette, ColorToken::WorkspaceRail)
            })
            .when(design == WorkspaceDesign::Studio, |el| {
                if palette.is_dark() {
                    el.border_1()
                        .border_color(color(palette, ColorToken::WorkspaceRule))
                } else {
                    el.shadow_sm()
                }
            })
            .hover(|s| s.bg(color(palette, ColorToken::BgHover)))
            .child(title)
            .child(
                row(cx)
                    .gap_2()
                    .items_center()
                    .child(reference::status(entry, presentation, cx))
                    .child(div().flex_1())
                    .child(ports),
            )
            .child(
                row(cx)
                    .items_center()
                    .gap_2()
                    .child(reference::project_footer(
                        project, summary, palette, locale, cx,
                    ))
                    .child(lifecycle)
                    .child(more),
            )
            .into_any_element();
    }
    if mode == ViewMode::Cards {
        return div()
            .id(SharedString::from(row_id))
            .hover(|style| style.bg(color(palette, ColorToken::BgHover)))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(color(palette, row_background))
            .border_1()
            .border_color(color(palette, ColorToken::BorderSubtle))
            .child(
                row(cx).items_center().gap_2().children(check).child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .overflow_hidden()
                        .child(name_cell()),
                ),
            )
            .child(tiny_image())
            .child(
                div()
                    .w_full()
                    .border_b_1()
                    .border_color(color(palette, ColorToken::BorderSubtle)),
            )
            .child(
                row(cx)
                    .items_center()
                    .gap_2()
                    .child(pill)
                    .child(div().flex_1())
                    .child(ports),
            )
            .child(
                row(cx)
                    .gap_2()
                    .justify_row_end()
                    .child(lifecycle)
                    .child(more),
            )
            .into_any_element();
    }
    let mut result = cell_row(palette, cx)
        .id(SharedString::from(row_id))
        .hover(|style| style.bg(color(palette, ColorToken::BgHover)));
    if mode == ViewMode::Table || checked {
        result = result.bg(color(palette, row_background));
    }
    if mode == ViewMode::Tree {
        result = result.padding_start(px(28.), cx);
    }
    if mode == ViewMode::List {
        result = result
            .h(px(61.))
            .children(check)
            .child(Icon::default().path("icons/box.svg").small())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().min_w_0().overflow_hidden().child(name_cell()))
                    .child(tiny_image()),
            );
    } else {
        result = result.child(div().w(px(28.)).children(check));
        if mode == ViewMode::Tree {
            result = result.child(Icon::empty().path("icons/box.svg").small());
        }
        result = result
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .when(presentation.stacked, |c| {
                        c.flex().flex_col().justify_center()
                    })
                    .child(name_cell())
                    .children(presentation.stacked.then(|| {
                        tiny_image()
                            .text_size(ui_size(12.))
                            .h(px(18.))
                            .line_height(px(18.))
                    })),
            )
            .when(!presentation.stacked, |r| {
                r.child(
                    column(image)
                        .font_family("IBM Plex Mono")
                        .when(PREVIEW, |cell| {
                            cell.text_size(ui_size(13.))
                                .text_color(color(palette, ColorToken::TextMuted))
                        }),
                )
            });
        if PREVIEW && mode == ViewMode::Table && presentation.layout.id {
            result = result.child(
                fixed_column(
                    108.,
                    isolate_technical_text(id.as_str().get(..12).unwrap_or(id.as_str())),
                )
                .text_size(ui_size(12.))
                .font_family("IBM Plex Mono")
                .text_color(color(palette, ColorToken::TextMuted)),
            );
        }
    }
    result = result
        .child(
            div()
                .w(px(if PREVIEW && mode == ViewMode::Table {
                    presentation.layout.state.into()
                } else {
                    120.
                }))
                .flex_shrink_0()
                .child(pill),
        )
        .children(
            (presentation.layout.ports || mode != ViewMode::Table).then(|| {
                div()
                    .w(px(112.))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .child(ports)
            }),
        );
    if mode != ViewMode::Tree && !presentation.compact {
        result = result.child(fixed_column(78., age_text(entry.created, locale)));
    }
    if PREVIEW {
        use marsa_ui::gpui_component::menu::ContextMenuExt as _;
        return result
            .child(
                row(cx)
                    .w(px(80.))
                    .flex_shrink_0()
                    .justify_center()
                    .items_center()
                    .gap_1()
                    .child(lifecycle.size(px(32.)))
                    .child(more),
            )
            .context_menu(move |menu, _, _| menu_for(menu))
            .into_any_element();
    }
    result.child(lifecycle).child(more).into_any_element()
}

fn action_icon(action: ContainerAction) -> IconName {
    match action {
        ContainerAction::Start | ContainerAction::Unpause => IconName::Play,
        ContainerAction::Stop => IconName::Square,
        ContainerAction::Restart => IconName::RefreshCw,
        ContainerAction::Pause => IconName::Pause,
    }
}

pub(super) fn action_button(
    entry: &ContainerSummary,
    target: ContainerTarget,
    action: ContainerAction,
    busy: bool,
    appearance: (Locale, Palette),
    entity: &marsa_ui::gpui::Entity<ContainerView>,
) -> Button {
    let (locale, palette) = appearance;
    let id = entry.id.as_str().to_owned();
    let external = target.endpoint().is_some();
    let weak = entity.downgrade();
    let icon = action_icon(action);
    let tint = match action {
        ContainerAction::Start | ContainerAction::Unpause => ColorToken::StatusRunning,
        ContainerAction::Stop | ContainerAction::Pause => ColorToken::StatusWarning,
        ContainerAction::Restart => ColorToken::AccentDefault,
    };
    let (en, ar) = action_label(action);
    Button::new((
        ElementId::from(if external {
            SharedString::from(format!("external-{en}"))
        } else {
            SharedString::from(en)
        }),
        SharedString::from(id),
    ))
    .outline()
    .size(px(36.))
    .p_0()
    .icon(Icon::new(icon).text_color(color(
        palette,
        if busy || !eligible(entry, action) {
            ColorToken::TextMuted
        } else {
            tint
        },
    )))
    .tooltip(copy(locale, en, ar))
    .accessibility_label(format!(
        "{} {}",
        copy(locale, en, ar),
        isolate_technical_text(name(entry))
    ))
    .disabled(busy || !eligible(entry, action))
    .on_click(move |_, _, cx| {
        let _ = weak.update(cx, |view, cx| {
            view.dispatch_target(target.clone(), action, cx)
        });
    })
}

pub(super) fn state_pill(state: &str, palette: Palette, locale: Locale, cx: &App) -> Div {
    let (foreground, background) = match state {
        "running" => (ColorToken::StatusRunning, ColorToken::StatusRunningBg),
        "paused" => (ColorToken::StatusPaused, ColorToken::StatusPausedBg),
        "restarting" => (ColorToken::StatusStarting, ColorToken::StatusStartingBg),
        _ => (ColorToken::StatusStopped, ColorToken::StatusStoppedBg),
    };
    let (en, ar) = state_label(state);
    row(cx)
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_full()
        .bg(color(palette, background))
        .text_color(color(palette, foreground))
        .text_size(ui_size(11.))
        .child(
            div()
                .size(px(8.))
                .rounded_full()
                .bg(color(palette, foreground)),
        )
        .child(copy(locale, en, ar))
}

fn published_ports(
    entry: &ContainerSummary,
    public_ip: Option<IpAddr>,
    palette: Palette,
    locale: Locale,
) -> Div {
    let ports = port_text(entry);
    let cell = div()
        .min_w_0()
        .truncate()
        .font_family("IBM Plex Mono")
        .text_size(ui_size(11.))
        .text_color(color(
            palette,
            if PREVIEW && public_ip.is_none() {
                ColorToken::TextMuted
            } else {
                ColorToken::AccentDefault
            },
        ))
        .when(PREVIEW, |c| c.text_size(ui_size(12.)));
    let Some(ip) = public_ip.filter(|ip| !ip.is_unspecified() && !ip.is_multicast()) else {
        return cell.child(ports);
    };
    let targets: BTreeSet<_> = entry
        .ports
        .iter()
        .filter(|port| port.protocol == "tcp")
        .filter_map(|port| port.public_port.filter(|port| *port != 0))
        .map(|port| {
            let scheme = if port == 443 { "https" } else { "http" };
            format!("{scheme}://{}", SocketAddr::new(ip, port))
        })
        .collect();
    if targets.is_empty() {
        return cell.child(ports);
    }
    let help = gui::GUI_ENVIRONMENT_OPEN_PUBLISHED_PORT.text(locale);
    cell.child(
        Button::new((
            ElementId::from("published-port-links"),
            SharedString::from(entry.id.as_str().to_owned()),
        ))
        .ghost()
        .small()
        .label(ports)
        .tooltip(help)
        .accessibility_label(help)
        .dropdown_menu(move |menu, _, _| {
            targets.iter().fold(menu, |menu, url| {
                let url = url.clone();
                menu.item(PopupMenuItem::new(isolate_technical_text(&url)).on_click(
                    move |_, _, cx| {
                        cx.open_url(&url);
                    },
                ))
            })
        }),
    )
}

pub(super) fn port_text(entry: &ContainerSummary) -> SharedString {
    let ports = entry
        .ports
        .iter()
        .filter_map(|port| {
            port.public_port
                .map(|published| format!("{published}:{}", port.private_port))
        })
        .collect::<Vec<_>>();
    if ports.is_empty() {
        "—".into()
    } else {
        isolate_technical_text(&ports.join(", "))
    }
}

pub(super) fn age_text(created: i64, locale: Locale) -> SharedString {
    let Ok(created) = u64::try_from(created) else {
        return "—".into();
    };
    if created == 0 {
        return "—".into();
    }
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return "—".into();
    };
    let seconds = now.as_secs().saturating_sub(created);
    let (amount, en, ar) = match seconds {
        0..60 => (seconds, "s", "ث"),
        60..3600 => (seconds / 60, "min", "د"),
        3600..86400 => (seconds / 3600, "h", "س"),
        _ => (seconds / 86400, "d", "ي"),
    };
    format!("{amount} {}", copy(locale, en, ar)).into()
}

fn column(value: SharedString) -> Div {
    div().flex_1().min_w_0().truncate().child(value)
}

fn fixed_column(width: f32, value: SharedString) -> Div {
    div().w(px(width)).flex_shrink_0().truncate().child(value)
}

/// One icon that expands or collapses every project group (matches Images/Volumes tooling).
fn group_toggle(
    groups: Rc<Vec<GroupKey>>,
    collapsed: &BTreeSet<GroupKey>,
    locale: Locale,
    cx: &Context<ContainerView>,
) -> Button {
    let expand = !collapsed.is_empty() && groups.iter().any(|group| collapsed.contains(group));
    let (label, icon) = if expand {
        (
            gui::GUI_DESKTOP_EXPAND_ALL_GROUPS,
            "icons/list-chevrons-up-down.svg",
        )
    } else {
        (
            gui::GUI_DESKTOP_COLLAPSE_ALL_GROUPS,
            "icons/list-chevrons-down-up.svg",
        )
    };
    let title = label.text(locale);
    Button::new("toggle-container-groups")
        .outline()
        .when(PREVIEW, |b| b.ghost().rounded(px(14.)))
        .size(px(Space::S36.pixels()))
        .p_0()
        .icon(Icon::default().path(icon))
        .accessibility_label(title)
        .tooltip(title)
        .on_click(cx.listener(move |view, _, _, cx| {
            if expand {
                for group in groups.iter() {
                    view.collapsed.remove(group);
                }
            } else {
                view.collapsed.extend(groups.iter().cloned());
            }
            cx.notify();
        }))
}

fn bulk_toolbar(
    view: &ContainerView,
    selection: SelectionSummary,
    screen: &ScreenContext<'_>,
    cx: &Context<ContainerView>,
) -> Div {
    let count = view.selected.len();
    let summary = match screen.locale {
        Locale::EnglishUs => format!("{count} selected"),
        Locale::Arabic if count == 1 => "عنصر واحد محدد".into(),
        Locale::Arabic if count == 2 => "عنصران محددان".into(),
        Locale::Arabic => format!("{count} عناصر محددة"),
    };
    let summary = if PREVIEW && view.command_pending {
        gui::GUI_DESKTOP_WORKING.text(screen.locale).to_string()
    } else if selection.hidden > 0 {
        format!(
            "{summary} · {} {}",
            selection.hidden,
            gui::GUI_WORKSPACE_HIDDEN.text(screen.locale)
        )
    } else {
        summary
    };
    let mut tools = row(cx)
        .items_center()
        .gap_2()
        .flex_wrap()
        .p_2()
        .when(PREVIEW, |bar| bar.py_1())
        .rounded_md()
        .bg(color(screen.palette, ColorToken::AccentSubtle))
        .child(
            div()
                .text_size(ui_size(12.))
                .text_color(color(screen.palette, ColorToken::AccentDefault))
                .child(summary),
        );
    if count == 1 {
        tools = tools.child(
            Button::new("open-selected-container")
                .outline()
                .size(px(36.))
                .p_0()
                .icon(Icon::default().path("icons/arrow-up-left.svg"))
                .accessibility_label(gui::GUI_DESKTOP_OPEN_DETAILS.text(screen.locale))
                .tooltip(gui::GUI_DESKTOP_OPEN_DETAILS.text(screen.locale))
                .on_click(cx.listener(|view, _, _, cx| {
                    if let Some(id) = view.selected.iter().next().cloned() {
                        view.open_detail(ContainerTarget::Marsa(id), cx);
                    }
                })),
        );
    }
    for ((action, icon), enabled) in BULK_ACTIONS.into_iter().zip(selection.enabled) {
        let (en, ar) = action_label(action);
        if !enabled && action != ContainerAction::Restart {
            continue;
        }
        tools = tools.child(
            Button::new(en)
                .outline()
                .size(px(36.))
                .p_0()
                .icon(icon)
                .accessibility_label(label(screen, en, ar))
                .tooltip(label(screen, en, ar))
                .disabled(view.command_pending || !enabled)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.dispatch(view.selected.iter().cloned().collect(), action, cx)
                })),
        );
    }
    tools
        .child(
            Button::new("remove-selected-containers")
                .outline()
                .size(px(36.))
                .p_0()
                .icon(Icon::default().path(REMOVE_ICON))
                .bg(color(screen.palette, ColorToken::StatusErrorBg))
                .text_color(color(screen.palette, ColorToken::StatusError))
                .accessibility_label(gui::GUI_DESKTOP_REMOVE.text(screen.locale))
                .tooltip(gui::GUI_DESKTOP_REMOVE.text(screen.locale))
                .disabled(view.command_pending)
                .on_click(cx.listener(|view, _, window, cx| {
                    view.request_remove(view.selected.iter().cloned().collect(), window, cx)
                })),
        )
        .child(
            Button::new("clear-container-selection")
                .outline()
                .size(px(36.))
                .p_0()
                .icon(IconName::Close)
                .accessibility_label(gui::GUI_DESKTOP_CLEAR_SELECTION.text(screen.locale))
                .tooltip(gui::GUI_DESKTOP_CLEAR_SELECTION.text(screen.locale))
                .on_click(cx.listener(|view, _, _, cx| {
                    view.selected = Rc::default();
                    view.selection_anchor = None;
                    cx.notify();
                })),
        )
}

#[cfg(feature = "qualification")]
pub(super) fn check_projection(view: &mut ContainerView, cx: &mut Context<ContainerView>) {
    assert!(
        cx.asset_source()
            .load(REMOVE_ICON)
            .is_ok_and(|data| data.is_some_and(|bytes| !bytes.is_empty())),
        "missing container removal icon"
    );
    let environment = super::Environment::Marsa;
    // An action can publish a refresh directly, outside the system observer.
    // Exercise both shared and sole-owner Arc::make_mut paths.
    let external = super::Environment::External {
        name: "fixture".into(),
        address: "unix:///fixture".into(),
    };
    for shared in [true, false] {
        let _observer = shared.then(|| view.external_inventory.clone());
        let previous = Projection::build(view, &external);
        assert!(previous.matches(view, &external));
        let _ = Arc::make_mut(&mut view.external_inventory);
        assert!(
            !previous.matches(view, &external),
            "stale external ordering"
        );
    }
    let mut original = Projection::build(view, &environment);
    assert!(original.matches(view, &environment));
    assert_eq!(original.total, 100);
    view.selected = Rc::new(view.state.containers().keys().cloned().collect());
    let all = original.selection_summary(view);
    assert!(all.all && !all.some && all.enabled == [true; 3]);
    let held = view.selected.clone();
    Rc::make_mut(&mut view.selected).retain(|id| {
        view.state
            .container(id)
            .is_some_and(|c| c.state == "running")
    });
    let running = original.selection_summary(view);
    assert!(!running.all && running.some && running.enabled == [false, true, true]);
    assert_eq!(held.len(), 100);
    Rc::make_mut(&mut view.selected).clear();
    let empty = original.selection_summary(view);
    assert!(!empty.all && !empty.some && empty.enabled == [false; 3]);
    view.selected = held;
    view.descending = true;
    assert!(!original.matches(view, &environment));
    view.descending = false;
    view.query = "worker-100".to_owned();
    assert!(!original.matches(view, &environment));
    let mut filtered = Projection::build(view, &environment);
    assert_eq!(filtered.total, 1);
    let one = filtered.selection_summary(view);
    assert!(one.all && one.enabled == [true; 3]);
    view.selected = Rc::default();
    view.query.clear();
    view.collapsed.extend(original.groups.iter().cloned());
    assert!(!original.matches(view, &environment));
    let collapsed = Projection::build(view, &environment);
    assert!(collapsed.rows.iter().all(|row| local_id(row).is_none()));
    assert_eq!(collapsed.total, 100);
    view.collapsed.clear();
    view.mode = ViewMode::List;
    assert!(!original.matches(view, &environment));
    view.mode = ViewMode::Table;
    view.filter = StatusFilter::Updates;
    assert!(!original.matches(view, &environment));
    assert_eq!(Projection::build(view, &environment).total, 0);
    view.filter = StatusFilter::All;
}

#[cfg(all(feature = "qualification", feature = "design-preview"))]
impl ContainerView {
    pub(crate) fn assert_running_filter(&self) {
        assert!(self.filter == StatusFilter::Running);
        assert_eq!(self.projection.as_ref().map(|p| p.total), Some(6));
    }

    pub(crate) fn assert_project_health(&self) {
        let p = self.projection.as_ref().expect("visible table");
        assert_eq!(p.total, 1);
        assert_eq!(p.totals.states, [6, 1, 2, 1, 0]);
        assert_eq!(p.totals.unhealthy, 1);
        assert_eq!(p.projects.len(), 2);
        assert!(matches!(
            p.rows.first(),
            Some(TableRow::Group {
                count: 3,
                matched: 1,
                running: 2,
                unhealthy: 1,
                ..
            })
        ));
    }
}
