//! Images table: usage filter, sort, columns, multi-select, and row actions.

use marsa_client::docker::{ContainerId, ContainerSummary, ImageSummary};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

use marsa_ui::{
    ColorToken, Locale,
    components::inputs::search_input,
    gpui::{
        App, Context, Div, Entity, IntoElement, ParentElement as _, SharedString, Styled as _,
        UniformListScrollHandle, Window, div, px, uniform_list,
    },
    gpui_component::{
        Disableable, Icon, Placement,
        button::{Button, ButtonVariants as _},
        scroll::ScrollableElement as _,
    },
    gui_keys as gui,
    tokens::{scale::Space, typography::Role},
};

use crate::{
    screens::{
        common::{ScreenContext, message, row},
        table::{
            ColumnId, ColumnsPickerState, SelectionToolbar, SortField, SortMenuState, SortOrder,
            TableViewMode, UsageFilter, cell, default_flex, idle_toolbar, selection_toolbar,
            sortable_header, status_pill, table_row, table_shell, tag_badge,
        },
    },
    services::Services,
};

use super::{
    ResourceKind, ResourceSource, ResourcesView, forms::FormKind,
    image_details_trigger::ImageDetailsTrigger, rows::ResourceRow, text, tone,
};

/// Session-only Images table controls.
#[derive(Clone, Debug, Default)]
pub(super) struct ImagesTableState {
    pub usage: UsageFilter,
    pub sort: SortMenuState,
    pub columns: ColumnsPickerState,
    pub view: TableViewMode,
    pub selected: Rc<BTreeSet<String>>,
    visible_selection: RefCell<VisibleSelection>,
    pub(super) scroll: UniformListScrollHandle,
}

// Weak handles keep retired selections and resource rows out of the cache.
// Rc::make_mut detaches weak handles even with just one strong owner.
#[derive(Clone, Debug, Default)]
struct VisibleSelection {
    rows: std::rc::Weak<Vec<ResourceRow>>,
    keys: std::rc::Weak<BTreeSet<String>>,
    count: usize,
}

impl ImagesTableState {
    fn selected_visible(&self, rows: &Rc<Vec<ResourceRow>>) -> usize {
        if self.selected.is_empty() {
            return 0;
        }
        let mut cached = self.visible_selection.borrow_mut();
        let keys = Rc::downgrade(&self.selected);
        let current = Rc::downgrade(rows);
        if !cached.keys.ptr_eq(&keys) || !cached.rows.ptr_eq(&current) {
            *cached = VisibleSelection {
                count: rows
                    .iter()
                    .filter(|row| self.selected.contains(row.key()))
                    .count(),
                rows: current,
                keys,
            };
        }
        cached.count
    }
}

// Keep one local projection per active image view. Weak identities prevent
// retaining retired Docker snapshots. External workspaces are never mixed in.
struct Projection {
    containers: Weak<BTreeMap<ContainerId, ContainerSummary>>,
    images: Weak<BTreeMap<String, ImageSummary>>,
    locale: Locale,
    query: String,
    usage: UsageFilter,
    sort: SortMenuState,
    built: Instant,
    rows: Rc<Vec<ResourceRow>>,
}

#[derive(Default)]
pub(super) struct ImageRows(RefCell<Option<Projection>>);

impl ImageRows {
    pub(super) fn clear(&self) {
        self.0.take();
    }

    pub(super) fn local(
        &self,
        screen: &ScreenContext<'_>,
        query: &str,
        controls: &ImagesTableState,
    ) -> Rc<Vec<ResourceRow>> {
        let containers = Arc::downgrade(&screen.state.containers());
        let images = Arc::downgrade(&screen.state.images());
        if let Some(old) = self.0.borrow().as_ref()
            && old.containers.ptr_eq(&containers)
            && old.images.ptr_eq(&images)
            && old.locale == screen.locale
            && old.query == query
            && old.usage == controls.usage
            && old.sort == controls.sort
            && old.built.elapsed() < Duration::from_secs(60)
        {
            return old.rows.clone();
        }
        let mut rows = super::rows::snapshot_rows(screen, ResourceKind::Images, &BTreeMap::new());
        filter_and_sort(&mut rows, query, controls.usage, controls.sort);
        let rows = Rc::new(rows);
        self.0.replace(Some(Projection {
            containers,
            images,
            locale: screen.locale,
            query: query.to_owned(),
            usage: controls.usage,
            sort: controls.sort,
            built: Instant::now(),
            rows: rows.clone(),
        }));
        rows
    }
}

impl ResourcesView {
    pub(super) fn clear_image_selection(&mut self, cx: &mut Context<Self>) {
        self.images.selected = Rc::default();
        cx.notify();
    }

    pub(super) fn set_image_usage(&mut self, usage: UsageFilter, cx: &mut Context<Self>) {
        self.images.usage = usage;
        cx.notify();
    }

    pub(super) fn set_image_sort(&mut self, sort: SortMenuState, cx: &mut Context<Self>) {
        self.images.sort = sort;
        cx.notify();
    }

    pub(super) fn set_image_columns(
        &mut self,
        columns: ColumnsPickerState,
        cx: &mut Context<Self>,
    ) {
        self.images.columns = columns;
        cx.notify();
    }

    pub(super) fn set_image_view(&mut self, view: TableViewMode, cx: &mut Context<Self>) {
        self.images.view = view;
        cx.notify();
    }

    pub(super) fn reset_image_filters(&mut self, cx: &mut Context<Self>) {
        self.images = ImagesTableState::default();
        cx.notify();
    }

    pub(super) fn toggle_image_selection(
        &mut self,
        key: String,
        checked: bool,
        cx: &mut Context<Self>,
    ) {
        let selected = Rc::make_mut(&mut self.images.selected);
        if checked {
            selected.insert(key);
        } else {
            selected.remove(&key);
        }
        cx.notify();
    }

    fn select_visible_images(
        &mut self,
        rows: &[ResourceRow],
        checked: bool,
        cx: &mut Context<Self>,
    ) {
        let selected = Rc::make_mut(&mut self.images.selected);
        if checked {
            selected.extend(rows.iter().map(|r| r.key().to_owned()));
        } else {
            for row in rows {
                selected.remove(row.key());
            }
        }
        cx.notify();
    }
}

/// Compact trailing actions for the Images idle toolbar.
pub(super) fn action_rail(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    data: &ResourcesView,
    source: Option<ResourceSource>,
    available: bool,
) -> Div {
    let busy = data.busy.is_some();
    let disabled = screen.services.is_none() || !available || busy;
    let appearance = (screen.locale, screen.palette, screen.display);
    let service = screen.services.cloned();
    row(screen.locale)
        .items_center()
        .gap_1()
        .child(toolbar_icon(
            "refresh-images",
            "icons/refresh-cw.svg",
            message(screen.locale, gui::GUI_DESKTOP_REFRESH_IMAGES),
            disabled,
            {
                let view = view.downgrade();
                let service = service.clone();
                let external = source.is_some();
                move |_, _, cx| {
                    let Some(service) = service.clone() else {
                        return;
                    };
                    let _ = view.update(cx, |view, cx| {
                        if view.busy.is_some() {
                            return;
                        }
                        view.busy = Some(ResourceKind::Images);
                        view.outcome = None;
                        view.operation = Some(cx.spawn(async move |view, cx| {
                            if external {
                                let _ = view.update(cx, |view, cx| {
                                    view.busy = None;
                                    cx.emit(super::ExternalResourcesChanged);
                                    cx.refresh_windows();
                                });
                                return;
                            }
                            let _ = service.refresh().result().await;
                            let _ = view.update(cx, |view, cx| {
                                view.busy = None;
                                cx.refresh_windows();
                            });
                        }));
                        cx.refresh_windows();
                    });
                }
            },
        ))
        .child(toolbar_form_icon(
            screen,
            view,
            "pull-image",
            "icons/download.svg",
            message(screen.locale, gui::GUI_DESKTOP_PULL_IMAGE),
            disabled,
            FormKind::Pull,
            source.clone(),
            appearance,
            service.clone(),
        ))
        .child(toolbar_form_icon(
            screen,
            view,
            "load-image-tar",
            "icons/upload.svg",
            message(screen.locale, gui::GUI_DESKTOP_LOAD_IMAGE_FROM_TAR),
            disabled,
            FormKind::ImportImage,
            source.clone(),
            appearance,
            service.clone(),
        ))
        .child(cleanup_button(screen, service.is_some()))
}

fn toolbar_icon(
    id: &'static str,
    icon: &'static str,
    label: SharedString,
    disabled: bool,
    on_click: impl Fn(&marsa_ui::gpui::ClickEvent, &mut Window, &mut marsa_ui::gpui::App) + 'static,
) -> Button {
    Button::new(id)
        .outline()
        .size(px(Space::S36.pixels()))
        .p_0()
        .icon(Icon::default().path(icon))
        .accessibility_label(label.clone())
        .tooltip(label)
        .disabled(disabled)
        .on_click(on_click)
}

#[allow(clippy::too_many_arguments)]
fn toolbar_form_icon(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    id: &'static str,
    icon: &'static str,
    label: SharedString,
    disabled: bool,
    kind: FormKind,
    source: Option<ResourceSource>,
    appearance: (
        Locale,
        marsa_ui::Palette,
        marsa_ui::preferences::DisplaySettings,
    ),
    service: Option<Arc<Services>>,
) -> Button {
    let _ = screen;
    let state = view.clone();
    toolbar_icon(id, icon, label, disabled, move |_, window, cx| {
        if let Some(service) = &service {
            state.update(cx, |state, cx| {
                state.open_form(
                    (kind.clone(), source.clone()),
                    appearance,
                    Arc::clone(service),
                    window,
                    cx,
                );
            });
        }
    })
}

fn cleanup_button(screen: &ScreenContext<'_>, available: bool) -> impl IntoElement {
    let label = message(screen.locale, gui::GUI_SYSTEM_DISK_REVIEW);
    Button::new("review-image-cleanup")
        .outline()
        .h(px(Space::S36.pixels()))
        .px_2()
        .disabled(!available)
        .accessibility_label(label.clone())
        .tooltip(label)
        .child(Icon::default().path("icons/trash.svg").size(px(16.)))
        .on_click(|_, window, cx| {
            window.dispatch_action(Box::new(crate::desktop::NavigateToDisk), cx);
        })
}

pub(super) fn filter_and_sort(
    rows: &mut Vec<ResourceRow>,
    query: &str,
    usage: UsageFilter,
    sort: SortMenuState,
) {
    rows.retain(|row| {
        row.matches(query)
            && row
                .image
                .as_ref()
                .is_none_or(|meta| usage.matches(meta.usage))
    });
    rows.sort_by(|left, right| {
        let ordering = compare_rows(left, right, sort.field);
        match sort.order {
            SortOrder::Ascending => ordering,
            SortOrder::Descending => ordering.reverse(),
        }
    });
}

fn compare_rows(left: &ResourceRow, right: &ResourceRow, field: SortField) -> std::cmp::Ordering {
    let left_meta = left.image.as_ref();
    let right_meta = right.image.as_ref();
    match field {
        SortField::Name => left.display_name().cmp(right.display_name()),
        SortField::Tags => left_meta
            .map(|meta| meta.tag_count)
            .cmp(&right_meta.map(|meta| meta.tag_count)),
        SortField::Size => left_meta
            .map(|meta| meta.size)
            .cmp(&right_meta.map(|meta| meta.size)),
        SortField::Age => left_meta
            .map(|meta| meta.created)
            .cmp(&right_meta.map(|meta| meta.created)),
        SortField::State => left_meta
            .map(|meta| meta.usage)
            .cmp(&right_meta.map(|meta| meta.usage)),
    }
}

pub(super) fn render_table(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    data: &ResourcesView,
    rows: Rc<Vec<ResourceRow>>,
    trailing: Div,
    show_sources: bool,
) -> Div {
    let selected_visible = data.images.selected_visible(&rows);
    let selection = SelectionToolbar {
        selected: selected_visible,
        total: rows.len(),
        select_all_checked: !rows.is_empty() && selected_visible == rows.len(),
        select_all_indeterminate: selected_visible > 0 && selected_visible < rows.len(),
    };
    let search = div().w(px(224.)).child(search_input(
        &data.filter,
        gui::GUI_DESKTOP_FILTER_RESOURCES.text(screen.locale),
    ));

    let toolbar = if selected_visible > 0 {
        let clear = view.downgrade();
        let bulk = bulk_remove_button(
            screen,
            view,
            rows.clone(),
            data.images.selected.clone(),
            data.busy.is_some(),
        );
        selection_toolbar(
            screen,
            selection,
            move |cx| {
                let _ = clear.update(cx, |view, cx| view.clear_image_selection(cx));
            },
            bulk,
        )
    } else {
        let usage_view = view.downgrade();
        let sort_view = view.downgrade();
        let columns_view = view.downgrade();
        let mode_view = view.downgrade();
        let reset_view = view.downgrade();
        idle_toolbar(
            screen,
            data.images.usage,
            data.images.sort,
            data.images.columns.clone(),
            data.images.view,
            search,
            trailing,
            move |usage, cx| {
                let _ = usage_view.update(cx, |view, cx| view.set_image_usage(usage, cx));
            },
            move |sort, cx| {
                let _ = sort_view.update(cx, |view, cx| view.set_image_sort(sort, cx));
            },
            move |columns, cx| {
                let _ = columns_view.update(cx, |view, cx| view.set_image_columns(columns, cx));
            },
            move |mode, cx| {
                let _ = mode_view.update(cx, |view, cx| view.set_image_view(mode, cx));
            },
            move |cx| {
                let _ = reset_view.update(cx, |view, cx| view.reset_image_filters(cx));
            },
        )
    };

    let columns = data.images.columns.visible_ids();
    let sort = data.images.sort;
    let sort_view = view.downgrade();
    let select_view = view.downgrade();
    let select_rows = rows.clone();
    let header = row(screen.locale)
        .items_center()
        .w_full()
        .gap(px(Space::S8.pixels()))
        .px(px(Space::S12.pixels()))
        .py(px(Space::S8.pixels()))
        .child(
            marsa_ui::gpui_component::checkbox::Checkbox::new("select-all-images")
                .checked(selection.select_all_checked)
                .indeterminate(selection.select_all_indeterminate)
                .accessibility_label(message(screen.locale, gui::GUI_DESKTOP_SELECT_ALL_IMAGES))
                .on_click(move |checked, _, cx| {
                    let _ = select_view.update(cx, |view, cx| {
                        view.select_visible_images(&select_rows, *checked, cx);
                    });
                }),
        )
        .children(columns.iter().map(|&column| {
            let flex = default_flex(column);
            let sort_view = sort_view.clone();
            sortable_header(screen, column, sort, flex, move |next, cx| {
                let _ = sort_view.update(cx, |view, cx| view.set_image_sort(next, cx));
            })
        }));

    // Capture one immutable projection. GPUI requests only the viewport
    // (plus its measurement row), even with a large selection.
    let (locale, palette, display) = (screen.locale, screen.palette, screen.display);
    let state = screen.state.clone();
    let services = screen.services.cloned();
    let view = view.clone();
    let mode = data.images.view;
    let list = uniform_list("images-table-rows", rows.len(), move |range, _, cx| {
        #[cfg(feature = "qualification")]
        crate::screens::containers::qualification::count_rows(range.len());
        let data = view.read(cx);
        let screen = ScreenContext {
            locale,
            palette,
            display,
            state: &state,
            services: services.as_ref(),
        };
        range
            .map(|index| {
                let entry = &rows[index];
                match mode {
                    TableViewMode::Table => image_table_row(
                        &screen,
                        &view,
                        entry,
                        &data.images.selected,
                        &columns,
                        show_sources,
                        data,
                    )
                    .into_any_element(),
                    TableViewMode::List => image_list_row(
                        &screen,
                        &view,
                        entry,
                        &data.images.selected,
                        &columns,
                        show_sources,
                        data,
                    )
                    .into_any_element(),
                }
            })
            .collect()
    })
    .track_scroll(&data.images.scroll)
    .flex_1()
    .min_h_0();
    let body = div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(list)
        .vertical_scrollbar(&data.images.scroll);
    table_shell(screen, toolbar, header, body)
}

fn bulk_remove_button(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    rows: Rc<Vec<ResourceRow>>,
    selected: Rc<BTreeSet<String>>,
    busy: bool,
) -> Div {
    let state = view.clone();
    let appearance = (screen.locale, screen.palette, screen.display);
    let service = screen.services.cloned();
    row(screen.locale).child(
        Button::new("bulk-remove-images")
            .danger()
            .h(px(Space::S36.pixels()))
            .icon(Icon::default().path("icons/trash.svg"))
            .label(message(screen.locale, gui::GUI_DESKTOP_REMOVE))
            .disabled(service.is_none() || busy)
            .on_click(move |_, window, cx| {
                let Some(service) = &service else {
                    return;
                };
                // Materialize confirmation data once, from the same rows and
                // selection the user saw. Ignore clicks on a retired selection.
                if !Rc::ptr_eq(&selected, &state.read(cx).images.selected) {
                    return;
                }
                let mut visible = rows
                    .iter()
                    .filter(|row| selected.contains(row.key()))
                    .peekable();
                let Some(first) = visible.peek() else { return };
                let source = first.source().cloned();
                let mut items = visible
                    .map(|row| (row.id.clone(), row.action_target.clone(), row.users.clone()))
                    .collect::<Vec<_>>();
                let kind = if items.len() == 1 {
                    let Some((id, reference, users)) = items.pop() else {
                        return;
                    };
                    FormKind::RemoveImage {
                        id,
                        reference,
                        users,
                    }
                } else {
                    FormKind::RemoveImages { items }
                };
                state.update(cx, |state, cx| {
                    state.images.selected = Rc::default();
                    state.open_form((kind, source), appearance, Arc::clone(service), window, cx);
                });
            }),
    )
}

fn image_table_row(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    entry: &ResourceRow,
    selected: &BTreeSet<String>,
    columns: &[ColumnId],
    show_sources: bool,
    data: &ResourcesView,
) -> impl IntoElement {
    let key = entry.key().to_owned();
    let checked = selected.contains(&key);
    let is_selected = data.selection.as_ref().is_some_and(|(kind, selected_key)| {
        *kind == ResourceKind::Images
            && entry.selected(selected_key)
            && entry.endpoint() == data.selected_endpoint.as_ref()
    });
    let toggle_view = view.downgrade();
    let open_detail = details_opener(screen, view, entry);
    let cells = columns
        .iter()
        .map(|&column| {
            cell(
                default_flex(column),
                image_cell(
                    screen,
                    view,
                    entry,
                    column,
                    show_sources,
                    data,
                    open_detail.clone(),
                ),
            )
        })
        .collect::<Vec<_>>();
    table_row(
        screen,
        key.clone(),
        is_selected,
        checked,
        message(screen.locale, gui::GUI_DESKTOP_SELECT_IMAGE),
        move |checked, cx| {
            let _ = toggle_view.update(cx, |view, cx| {
                view.toggle_image_selection(key.clone(), checked, cx);
            });
        },
        open_detail,
        cells,
    )
}

fn image_list_row(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    entry: &ResourceRow,
    selected: &BTreeSet<String>,
    columns: &[ColumnId],
    show_sources: bool,
    data: &ResourcesView,
) -> impl IntoElement {
    let meta_bits = columns
        .iter()
        .copied()
        .filter(|column| !matches!(column, ColumnId::Image | ColumnId::Actions))
        .filter_map(|column| list_meta(screen, entry, column))
        .collect::<Vec<_>>();
    let subtitle = meta_bits.join(" · ");
    let show_actions = columns.contains(&ColumnId::Actions);
    let open_detail = details_opener(screen, view, entry);
    let body = row(screen.locale)
        .w_full()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(image_identity(
                    screen,
                    entry,
                    show_sources,
                    open_detail.clone(),
                ))
                .child(
                    text(screen, Role::Small, subtitle)
                        .text_color(tone(screen, ColorToken::TextMuted))
                        .truncate(),
                ),
        )
        .children(show_actions.then(|| actions_cell(screen, view, entry, data)));
    let key = entry.key().to_owned();
    let checked = selected.contains(&key);
    let is_selected = data.selection.as_ref().is_some_and(|(kind, selected_key)| {
        *kind == ResourceKind::Images
            && entry.selected(selected_key)
            && entry.endpoint() == data.selected_endpoint.as_ref()
    });
    let toggle_view = view.downgrade();
    table_row(
        screen,
        key.clone(),
        is_selected,
        checked,
        message(screen.locale, gui::GUI_DESKTOP_SELECT_IMAGE),
        move |checked, cx| {
            let _ = toggle_view.update(cx, |view, cx| {
                view.toggle_image_selection(key.clone(), checked, cx);
            });
        },
        open_detail,
        [div().flex_1().min_w_0().child(body)],
    )
}

fn list_meta(screen: &ScreenContext<'_>, entry: &ResourceRow, column: ColumnId) -> Option<String> {
    let meta = entry.image.as_ref()?;
    Some(match column {
        ColumnId::Tags => meta.tag_count.to_string(),
        ColumnId::Size => entry.cells.get(2).cloned().unwrap_or_default(),
        ColumnId::Age => entry.cells.get(3).cloned().unwrap_or_default(),
        ColumnId::State => meta.usage.label(screen.locale).to_string(),
        ColumnId::Image | ColumnId::Actions => return None,
    })
}

fn image_cell(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    entry: &ResourceRow,
    column: ColumnId,
    show_sources: bool,
    data: &ResourcesView,
    open_detail: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    match column {
        ColumnId::Image => image_identity(screen, entry, show_sources, open_detail),
        ColumnId::Tags => tags_cell(screen, entry),
        ColumnId::Size => muted_text(screen, entry.cells.get(2).cloned().unwrap_or_default()),
        ColumnId::Age => age_cell(screen, entry),
        ColumnId::State => {
            let meta = entry.image.as_ref();
            let (fg, bg) = meta
                .map(|meta| meta.usage.tone())
                .unwrap_or((ColorToken::StatusStopped, ColorToken::StatusStoppedBg));
            let label = meta
                .map(|meta| meta.usage.label(screen.locale))
                .unwrap_or_else(|| message(screen.locale, gui::GUI_DESKTOP_UNUSED));
            status_pill(screen, label, fg, bg)
        }
        ColumnId::Actions => actions_cell(screen, view, entry, data),
    }
}

fn age_cell(screen: &ScreenContext<'_>, entry: &ResourceRow) -> Div {
    let relative = entry.cells.get(3).cloned().unwrap_or_default();
    let absolute = entry
        .image
        .as_ref()
        .and_then(|meta| {
            marsa_ui::locale_format::date_time_utc(
                screen.locale,
                screen.display.time_format,
                meta.created,
            )
        })
        .unwrap_or_else(|| relative.clone());
    let key = SharedString::from(entry.key().to_owned());
    // Ghost button tooltip above the cell; custom child keeps the date start-aligned.
    div().w_full().child(
        Button::new((marsa_ui::gpui::ElementId::from("image-age"), key))
            .ghost()
            .compact()
            .p_0()
            .w_full()
            .tooltip(absolute)
            .tooltip_placement(Placement::Top)
            .child(
                div()
                    .w_full()
                    .text_color(tone(screen, ColorToken::TextMuted))
                    .child(text(screen, Role::Small, relative)),
            ),
    )
}

fn details_opener(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    entry: &ResourceRow,
) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
    let view = view.downgrade();
    let entry = Arc::new(entry.clone());
    let service = screen.services.cloned();
    let appearance = (screen.locale, screen.palette, screen.display);
    move |window, cx| {
        if let Some(service) = &service {
            let _ = view.update(cx, |view, cx| {
                view.open_image_detail(&entry, appearance, Arc::clone(service), window, cx);
            });
        }
    }
}

fn image_identity(
    screen: &ScreenContext<'_>,
    entry: &ResourceRow,
    show_sources: bool,
    open_detail: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let details = gui::GUI_DESKTOP_IMAGE_DETAILS.text(screen.locale);
    let accessible_name = format!(
        "{details} · {}",
        marsa_ui::direction::isolate_technical_text(entry.display_name())
    );
    row(screen.locale)
        .gap_2()
        .items_center()
        .min_w_0()
        .child(ImageDetailsTrigger::new(
            entry.key(),
            details,
            accessible_name.into(),
            screen.services.is_some(),
            open_detail,
        ))
        .child(
            text(screen, Role::Small, entry.display_name().to_owned())
                .font_family("IBM Plex Mono")
                .flex_1()
                .min_w_0()
                .truncate(),
        )
        .children(show_sources.then(|| {
            crate::screens::external_inventory::source_badge(
                screen.palette,
                entry
                    .source()
                    .map_or_else(|| "Marsa".into(), |source| source.badge.clone()),
            )
        }))
}

fn tags_cell(screen: &ScreenContext<'_>, entry: &ResourceRow) -> Div {
    let Some(meta) = entry.image.as_ref() else {
        return muted_text(screen, "0".into());
    };
    let count = SharedString::from(meta.tag_count.to_string());
    row(screen.locale)
        .gap_1()
        .items_center()
        .min_w_0()
        .child(tag_badge(
            screen,
            count,
            ColorToken::TextPrimary,
            ColorToken::BgSubtle,
        ))
        .children(meta.in_use_tag.as_ref().map(|tag| {
            tag_badge(
                screen,
                SharedString::from(tag.clone()),
                ColorToken::StatusRunning,
                ColorToken::StatusRunningBg,
            )
        }))
}

fn muted_text(screen: &ScreenContext<'_>, value: String) -> Div {
    text(screen, Role::Small, value)
        .text_color(tone(screen, ColorToken::TextMuted))
        .truncate()
}

/// Parent-table actions: run · push · delete. Layers live in the details modal.
fn actions_cell(
    screen: &ScreenContext<'_>,
    view: &Entity<ResourcesView>,
    entry: &ResourceRow,
    data: &ResourcesView,
) -> Div {
    let busy = data.busy.is_some();
    let appearance = (screen.locale, screen.palette, screen.display);
    let service = screen.services.cloned();
    let source = entry.source().cloned();
    let run = FormKind::Run {
        id: entry.id.clone(),
        reference: entry.action_target.clone(),
    };
    let push = FormKind::PushImage {
        id: entry.id.clone(),
        reference: entry.action_target.clone(),
    };
    let remove = FormKind::RemoveImage {
        id: entry.id.clone(),
        reference: entry.action_target.clone(),
        users: entry.users.clone(),
    };
    let can_push = !entry.action_target.is_empty()
        && entry.action_target != entry.id
        && !entry.action_target.contains('@');
    let can_run = !entry.action_target.is_empty();
    row(screen.locale)
        .gap_1()
        .items_center()
        .child(action_icon(
            entry,
            "run",
            "icons/play.svg",
            message(screen.locale, gui::GUI_DESKTOP_RUN_IMAGE),
            service.is_none() || busy || !can_run,
            view,
            run,
            source.clone(),
            appearance,
            service.clone(),
        ))
        .child(action_icon(
            entry,
            "push",
            "icons/upload.svg",
            message(screen.locale, gui::GUI_DESKTOP_PUSH_IMAGE),
            service.is_none() || busy || !can_push,
            view,
            push,
            source.clone(),
            appearance,
            service.clone(),
        ))
        .child(action_icon(
            entry,
            "remove",
            "icons/trash.svg",
            message(screen.locale, gui::GUI_DESKTOP_REMOVE_IMAGE),
            service.is_none() || busy,
            view,
            remove,
            source,
            appearance,
            service,
        ))
}

#[allow(clippy::too_many_arguments)]
fn action_icon(
    entry: &ResourceRow,
    id: &'static str,
    icon: &'static str,
    label: SharedString,
    disabled: bool,
    view: &Entity<ResourcesView>,
    kind: FormKind,
    source: Option<ResourceSource>,
    appearance: (
        Locale,
        marsa_ui::Palette,
        marsa_ui::preferences::DisplaySettings,
    ),
    service: Option<Arc<Services>>,
) -> Button {
    let state = view.clone();
    let row_key = SharedString::from(format!("{id}:{}", entry.key()));
    Button::new(row_key)
        .ghost()
        .size(px(28.))
        .p_0()
        .icon(Icon::default().path(icon))
        .accessibility_label(label.clone())
        .tooltip(label)
        .disabled(disabled)
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if let Some(service) = &service {
                state.update(cx, |state, cx| {
                    state.open_form(
                        (kind.clone(), source.clone()),
                        appearance,
                        Arc::clone(service),
                        window,
                        cx,
                    );
                });
            }
        })
}

#[cfg(feature = "qualification")]
impl ResourcesView {
    pub(crate) fn select_fixture(&mut self, count: usize, cx: &mut Context<Self>) {
        let rows = self.image_rows.0.borrow().as_ref().map(|p| p.rows.clone());
        if let Some(rows) = rows {
            self.select_visible_images(&rows, true, cx);
        }
        assert_eq!(self.images.selected.len(), count);
    }

    pub(crate) fn exercise_images(&mut self, index: usize, list: bool, cx: &mut Context<Self>) {
        self.images.view = if list {
            TableViewMode::List
        } else {
            TableViewMode::Table
        };
        self.images
            .scroll
            .scroll_to_item_strict(index, marsa_ui::gpui::ScrollStrategy::Top);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{AppState, ResourceSnapshot};
    use marsa_ui::Palette;

    #[test]
    fn local_image_projection_reuses_rows_until_filters_or_inventory_change() {
        let state = AppState::index_resources(ResourceSnapshot {
            images: (0..1_000)
                .map(|i| ImageSummary {
                    id: format!("sha256:{i:064x}"),
                    repo_tags: vec![format!("app:{i}")],
                    repo_digests: vec![],
                    created: 0,
                    size: 1,
                })
                .collect(),
            ..Default::default()
        });
        let cache = ImageRows::default();
        let controls = ImagesTableState::default();
        for locale in [Locale::EnglishUs, Locale::Arabic] {
            for palette in [Palette::Light, Palette::Dark] {
                let screen = ScreenContext {
                    locale,
                    palette,
                    state: &state,
                    display: Default::default(),
                    services: None,
                };
                let rows = cache.local(&screen, "", &controls);
                assert_eq!(rows.len(), 1_000);
                let mut selection = ImagesTableState::default();
                Rc::make_mut(&mut selection.selected).insert(rows[0].key().to_owned());
                assert_eq!(selection.selected_visible(&rows), 1);
                Rc::make_mut(&mut selection.selected).insert(rows[1].key().to_owned());
                assert_eq!(selection.selected_visible(&rows), 2);
                let subset = Rc::new(vec![rows[1].clone()]);
                assert_eq!(selection.selected_visible(&subset), 1);
                assert_eq!(selection.selected_visible(&rows), 2);
                assert_eq!(Rc::strong_count(&subset), 1);
                assert!(Rc::ptr_eq(&rows, &cache.local(&screen, "", &controls)));
                assert!(cache.local(&screen, "absent-image", &controls).is_empty());
                let empty = AppState::default();
                let next = ScreenContext {
                    state: &empty,
                    ..screen
                };
                assert!(cache.local(&next, "", &controls).is_empty());
            }
        }
    }
}
