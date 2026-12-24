//! Normalize engine resources into the shared Foundations table layout.

use crate::screens::common::message;
use marsa_ui::gui_keys as gui;
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use marsa_ui::{
    ColorToken, Locale,
    gpui::{
        Div, Entity, InteractiveElement, IntoElement, ParentElement, Role as AccessibleRole,
        SharedString, StatefulInteractiveElement, Styled, div, px, uniform_list,
    },
    gpui_component::{Icon, IconName, scroll::ScrollableElement as _},
    locale_format::{self, SizeFormat},
    tokens::{
        scale::{Radius, Space},
        typography::Role,
    },
};

use crate::screens::common::{ScreenContext, copy, label};

use crate::screens::table::{UsageBucket, preferred_in_use_tag};

use super::{
    ResourceKind, ResourceSource, ResourcesView, forms::FormKind, logical_row, resource_icon, text,
    tone,
};

/// Aggregated Tags / usage fields for one Images table row.
#[derive(Clone, Debug)]
pub(super) struct ImageMeta {
    pub tag_count: usize,
    pub in_use_tag: Option<String>,
    pub usage: UsageBucket,
    pub created: i64,
    pub size: u64,
}

pub(super) struct Columns(Vec<(SharedString, f32)>);

impl Columns {
    pub(super) fn for_kind(screen: &ScreenContext<'_>, kind: ResourceKind) -> Self {
        let fields: &[(&str, &str, f32)] = match kind {
            ResourceKind::Images => &[
                ("Repository", "المستودع", 0.),
                ("Tag", "الوسم", 144.),
                ("Size", "الحجم", 96.),
                ("Age", "العمر", 96.),
                ("State", "الحالة", 112.),
            ],
            ResourceKind::Volumes => &[
                ("Name", "الاسم", 0.),
                ("Driver", "برنامج التشغيل", 144.),
                ("Size", "الحجم", 96.),
                ("Containers", "الحاويات", 200.),
            ],
            ResourceKind::Networks => &[
                ("Name", "الاسم", 0.),
                ("Driver", "برنامج التشغيل", 144.),
                ("Scope", "النطاق", 96.),
                ("Containers", "الحاويات", 200.),
            ],
            ResourceKind::Compose => &[
                ("Project", "المشروع", 0.),
                ("Services", "الخدمات", 168.),
                ("Running", "قيد التشغيل", 112.),
                ("Containers", "الحاويات", 112.),
            ],
        };
        Self(
            fields
                .iter()
                .map(|&(en, ar, width)| (label(screen, en, ar), width))
                .collect(),
        )
    }
}

#[derive(Clone)]
pub(super) struct ResourceRow {
    pub id: String,
    key: String,
    pub(super) cells: Vec<String>,
    pub details: Vec<(SharedString, String)>,
    status: Option<(ColorToken, ColorToken)>,
    pub(super) action_target: String,
    source: Option<ResourceSource>,
    pub(super) users: Vec<String>,
    references: Option<u64>,
    pub members: Vec<(marsa_client::docker::ContainerId, String)>,
    pub(super) image: Option<ImageMeta>,
}

impl ResourceRow {
    pub(super) fn selected(&self, key: &str) -> bool {
        self.key == key || (self.source.is_none() && self.id == key)
    }

    pub(super) fn with_source(mut self, source: ResourceSource) -> Self {
        self.key = external_key(&source.key, &self.key);
        self.source = Some(source);
        self
    }

    pub(super) fn source(&self) -> Option<&ResourceSource> {
        self.source.as_ref()
    }

    pub(super) fn endpoint(&self) -> Option<&marsa_client::docker::ExternalEndpoint> {
        self.source.as_ref().map(|source| &source.endpoint)
    }

    pub(super) fn key(&self) -> &str {
        &self.key
    }

    pub(super) fn display_name(&self) -> &str {
        self.cells.first().map_or(self.id.as_str(), String::as_str)
    }

    pub(super) fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.id.to_lowercase().contains(query)
            || self
                .cells
                .iter()
                .any(|value| value.to_lowercase().contains(query))
            || self
                .details
                .iter()
                .any(|(_, value)| value.to_lowercase().contains(query))
    }

    pub(super) fn actions(&self, kind: ResourceKind) -> Vec<FormKind> {
        match kind {
            ResourceKind::Images => {
                let mut actions = vec![
                    FormKind::TagImage {
                        id: self.id.clone(),
                        reference: self.action_target.clone(),
                    },
                    FormKind::ExportImage {
                        id: self.id.clone(),
                        reference: self.display_name().to_owned(),
                    },
                ];
                if !self.action_target.is_empty()
                    && self.action_target != self.id
                    && !self.action_target.contains('@')
                {
                    actions.push(FormKind::PushImage {
                        id: self.id.clone(),
                        reference: self.action_target.clone(),
                    });
                }
                if !self.action_target.is_empty() {
                    actions.insert(
                        0,
                        FormKind::Run {
                            id: self.id.clone(),
                            reference: self.action_target.clone(),
                        },
                    );
                }
                actions.push(FormKind::RemoveImage {
                    id: self.id.clone(),
                    reference: self.action_target.clone(),
                    users: self.users.clone(),
                });
                actions
            }
            ResourceKind::Volumes => vec![FormKind::RemoveVolume {
                name: self.id.clone(),
                users: self.users.clone(),
                in_use: self.references.is_some_and(|count| count != 0),
            }],
            ResourceKind::Networks => vec![
                FormKind::NetworkMembership {
                    id: self.id.clone(),
                    name: self.action_target.clone(),
                    attach: true,
                },
                FormKind::NetworkMembership {
                    id: self.id.clone(),
                    name: self.action_target.clone(),
                    attach: false,
                },
                FormKind::RemoveNetwork {
                    id: self.id.clone(),
                    name: self.action_target.clone(),
                    users: self.users.clone(),
                },
            ],
            ResourceKind::Compose if self.source.is_some() => vec![
                FormKind::ComposeDown {
                    project: self.id.clone(),
                    volumes: false,
                },
                FormKind::ComposeDown {
                    project: self.id.clone(),
                    volumes: true,
                },
            ],
            ResourceKind::Compose => vec![
                FormKind::ComposeUp {
                    project: self.id.clone(),
                },
                FormKind::ComposeRestart {
                    project: self.id.clone(),
                },
                FormKind::ComposeDown {
                    project: self.id.clone(),
                    volumes: false,
                },
                FormKind::ComposeDown {
                    project: self.id.clone(),
                    volumes: true,
                },
            ],
        }
    }
}

fn external_key(source: &str, key: &str) -> String {
    format!("external:{}:{source}:{key}", source.len())
}

pub(super) fn table(
    screen: &ScreenContext<'_>,
    kind: ResourceKind,
    columns: Columns,
    rows: Rc<Vec<ResourceRow>>,
    view: &Entity<ResourcesView>,
    show_sources: bool,
    scroll: &marsa_ui::gpui::UniformListScrollHandle,
) -> Div {
    let border = tone(screen, ColorToken::BorderSubtle);
    let header = logical_row(screen.locale)
        .items_center()
        .h(px(Space::S36.pixels()))
        .flex_shrink_0()
        .px(px(Space::S16.pixels()))
        .gap(px(Space::S16.pixels()))
        .bg(tone(screen, ColorToken::BgSubtle))
        .border_b_1()
        .border_color(border)
        .children(columns.0.iter().map(|(title, width)| {
            column(
                *width,
                text(screen, Role::Caption, title.clone())
                    .text_color(tone(screen, ColorToken::TextMuted)),
            )
        }))
        .child(div().w(px(16.)).flex_shrink_0());
    let table = div()
        .flex()
        .flex_col()
        .w_full()
        .flex_1()
        .min_h_0()
        .rounded(px(Radius::R12.pixels()))
        .border_1()
        .border_color(border)
        .overflow_hidden()
        .bg(tone(screen, ColorToken::BgElevated))
        .child(header);
    let (locale, palette, display) = (screen.locale, screen.palette, screen.display);
    let state = screen.state.clone();
    let services = screen.services.cloned();
    let view = view.clone();
    let list = uniform_list(
        ("resource-rows", kind as usize),
        rows.len(),
        move |range, _, _| {
            #[cfg(feature = "qualification")]
            crate::screens::containers::qualification::count_rows(range.len());
            let screen = &ScreenContext {
                locale,
                palette,
                display,
                state: &state,
                services: services.as_ref(),
            };
            range
                .map(|index| {
                    resource_row(
                        screen,
                        kind,
                        &columns,
                        &rows[index],
                        &view,
                        show_sources,
                        index + 1 == rows.len(),
                    )
                })
                .collect()
        },
    )
    .track_scroll(scroll)
    .flex_1()
    .min_h_0();
    table.child(
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(list)
            .vertical_scrollbar(scroll),
    )
}

fn resource_row(
    screen: &ScreenContext<'_>,
    kind: ResourceKind,
    columns: &Columns,
    row: &ResourceRow,
    view: &Entity<ResourcesView>,
    show_sources: bool,
    last: bool,
) -> impl IntoElement + use<> {
    let border = tone(screen, ColorToken::BorderSubtle);
    let id = row.key().to_owned();
    let entry = logical_row(screen.locale)
        .w_full()
        .items_center()
        .min_h(px(Space::S40.pixels() + Space::S4.pixels()))
        .flex_shrink_0()
        .px(px(Space::S16.pixels()))
        .gap(px(Space::S16.pixels()))
        .border_color(border);
    let entry = if !last { entry.border_b_1() } else { entry };
    let select = view.clone();
    let click_key = id.clone();
    let click_id = row.id.clone();
    let click_service = screen.services.cloned();
    let key_select = view.clone();
    let key_id = row.id.clone();
    let key_service = screen.services.cloned();
    let entry = entry.id(SharedString::from(id.clone()));
    let click_endpoint = row.endpoint().cloned();
    let key_endpoint = click_endpoint.clone();
    let entry = {
        entry
            .tab_stop(true)
            .role(AccessibleRole::Button)
            .aria_label(row.display_name().to_owned())
            .aria_description(gui::GUI_DESKTOP_OPEN_DETAILS.text(screen.locale))
            .cursor_pointer()
            .hover(|style| style.bg(tone(screen, ColorToken::BgHover)))
            .focus_visible(|style| {
                style
                    .inset_0()
                    .border_1()
                    .border_color(tone(screen, ColorToken::AccentFocus))
            })
            .on_click(move |_, _, cx| {
                select.update(cx, |view, cx| {
                    view.select(
                        kind,
                        click_key.clone(),
                        (&click_id, click_endpoint.clone()),
                        click_service.as_deref(),
                        cx,
                    );
                });
            })
            .on_key_down(move |event, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    key_select.update(cx, |view, cx| {
                        view.select(
                            kind,
                            id.clone(),
                            (&key_id, key_endpoint.clone()),
                            key_service.as_deref(),
                            cx,
                        );
                    });
                    cx.stop_propagation();
                }
            })
    };
    entry
        .children(columns.0.iter().zip(&row.cells).enumerate().map(
            |(index, ((_, width), value))| {
                if let Some((foreground, background)) = row.status.filter(|_| index == 4) {
                    let pill = logical_row(screen.locale)
                        .gap(px(Space::S8.pixels()))
                        .rounded(px(Radius::Full.pixels()))
                        .px(px(Space::S8.pixels()))
                        .py(px(Space::S4.pixels()))
                        .bg(tone(screen, background))
                        .child(
                            div()
                                .size(px(Space::S8.pixels()))
                                .rounded_full()
                                .bg(tone(screen, foreground)),
                        )
                        .child(
                            text(screen, Role::Small, value.clone())
                                .text_color(tone(screen, foreground)),
                        );
                    return column(*width, logical_row(screen.locale).child(pill))
                        .into_any_element();
                }
                let cell = if index == 0 {
                    logical_row(screen.locale)
                        .gap(px(Space::S8.pixels()))
                        .child(resource_icon(screen, kind))
                        .child(
                            text(screen, Role::Mono, value.clone())
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .children(show_sources.then(|| {
                            super::super::external_inventory::source_badge(
                                screen.palette,
                                row.source()
                                    .map_or_else(|| "Marsa".into(), |source| source.badge.clone()),
                            )
                        }))
                } else {
                    let role = match (kind, index) {
                        (ResourceKind::Images, 1)
                        | (ResourceKind::Volumes | ResourceKind::Networks, 1 | 3) => Role::Mono,
                        _ => Role::Small,
                    };
                    text(screen, role, value.clone())
                        .text_color(tone(screen, ColorToken::TextMuted))
                        .truncate()
                };
                column(*width, cell).into_any_element()
            },
        ))
        .child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .text_color(tone(screen, ColorToken::TextMuted))
                .child(Icon::new(IconName::ChevronRight)),
        )
}

fn column(width: f32, cell: Div) -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .flex_basis(px(0.))
        .flex_grow(if width == 0. { 320. } else { width })
        .child(cell)
}

pub(super) fn snapshot_rows(
    screen: &ScreenContext<'_>,
    kind: ResourceKind,
    volume_usage: &std::collections::BTreeMap<String, marsa_client::docker::VolumeUsage>,
) -> Vec<ResourceRow> {
    let containers = screen.state.containers();
    let missing = gui::GUI_DESKTOP_UNAVAILABLE.text(screen.locale);
    // A container may mount a volume twice or expose two endpoint aliases.
    // Preserve container order and count that container only once per resource.
    let mut attachments: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    if matches!(kind, ResourceKind::Volumes | ResourceKind::Networks) {
        let mut seen = BTreeSet::new();
        for container in containers.values() {
            seen.clear();
            if kind == ResourceKind::Volumes {
                seen.extend(
                    container
                        .mounts
                        .iter()
                        .filter(|m| m.kind == "volume")
                        .filter_map(|m| m.name.as_deref()),
                );
            } else if let Some(settings) = &container.network_settings {
                seen.extend(
                    settings
                        .networks
                        .values()
                        .map(|endpoint| endpoint.network_id.as_str()),
                );
            }
            for &key in &seen {
                attachments
                    .entry(key)
                    .or_default()
                    .push(container_name(container));
            }
        }
    }
    let mut usage_index = crate::projection::ImageUsers::default();
    if kind == ResourceKind::Images {
        for container in containers.values() {
            usage_index.insert(
                &container.image_id,
                &container.image,
                container_name(container),
            );
        }
    }
    match kind {
        ResourceKind::Images => screen
            .state
            .images()
            .values()
            .map(|image| {
                let users = usage_index.names(&image.id);
                let tags = image
                    .repo_tags
                    .iter()
                    .filter(|tag| tag.as_str() != "<none>:<none>")
                    .cloned()
                    .collect::<Vec<_>>();
                let tag_used = tags
                    .iter()
                    .map(|tag| usage_index.uses(&image.id, tag))
                    .collect::<Vec<_>>();
                let usage = UsageBucket::classify(!users.is_empty(), &tag_used);
                let in_use_tag = preferred_in_use_tag(&tags, &tag_used).map(str::to_owned);
                let (repository, _) = split_reference(
                    in_use_tag
                        .as_deref()
                        .or_else(|| tags.first().map(String::as_str)),
                );
                let repository =
                    repository.unwrap_or_else(|| gui::GUI_DESKTOP_UNTAGGED.text(screen.locale));
                let size = locale_format::bytes(screen.locale, SizeFormat::Decimal, image.size);
                let age =
                    format_age(screen.locale, image.created).unwrap_or_else(|| missing.to_owned());
                let action_target = in_use_tag
                    .clone()
                    .or_else(|| tags.first().cloned())
                    .unwrap_or_else(|| image.id.clone());
                let status = usage.tone();
                ResourceRow {
                    id: image.id.to_owned(),
                    key: image.id.to_owned(),
                    cells: vec![
                        repository.to_owned(),
                        tags.len().to_string(),
                        size.clone(),
                        age.clone(),
                        usage.label(screen.locale).to_string(),
                    ],
                    details: vec![
                        (
                            message(screen.locale, gui::GUI_DESKTOP_REFERENCE),
                            action_target.clone(),
                        ),
                        (message(screen.locale, gui::GUI_DESKTOP_SIZE), size),
                        (message(screen.locale, gui::GUI_DESKTOP_AGE), age),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_CONTAINERS),
                            joined(screen.locale, &users),
                        ),
                    ],
                    status: Some(status),
                    source: None,
                    action_target,
                    users,
                    references: None,
                    members: Vec::new(),
                    image: Some(ImageMeta {
                        tag_count: tags.len(),
                        in_use_tag,
                        usage,
                        created: image.created,
                        size: image.size,
                    }),
                }
            })
            .collect(),
        ResourceKind::Volumes => screen
            .state
            .volumes()
            .values()
            .map(|volume| {
                let users = attachments.remove(volume.name.as_str()).unwrap_or_default();
                let usage = volume_usage.get(&volume.name);
                let size = usage.and_then(|usage| usage.size_bytes).map_or_else(
                    || missing.to_owned(),
                    |size| locale_format::bytes(screen.locale, SizeFormat::Decimal, size),
                );
                let attached = if users.is_empty()
                    && usage
                        .and_then(|usage| usage.references)
                        .is_some_and(|count| count != 0)
                {
                    gui::GUI_DESKTOP_IN_USE.text(screen.locale).to_owned()
                } else {
                    joined(screen.locale, &users)
                };
                ResourceRow {
                    id: volume.name.clone(),
                    key: volume.name.clone(),
                    cells: vec![
                        volume.name.clone(),
                        volume.driver.clone(),
                        size.clone(),
                        attached.clone(),
                    ],
                    details: vec![
                        (
                            message(screen.locale, gui::GUI_DESKTOP_DRIVER),
                            volume.driver.clone(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_SCOPE),
                            volume.scope.clone(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_CREATED),
                            volume
                                .created_at
                                .as_deref()
                                .and_then(|value| {
                                    locale_format::rfc3339_utc(
                                        screen.locale,
                                        screen.display.time_format,
                                        value,
                                    )
                                })
                                .unwrap_or_else(|| missing.to_owned()),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_CONTAINERS),
                            attached,
                        ),
                    ],
                    status: None,
                    source: None,
                    action_target: volume.name.clone(),
                    users,
                    references: usage.and_then(|usage| usage.references),
                    members: Vec::new(),
                    image: None,
                }
            })
            .collect(),
        ResourceKind::Networks => screen
            .state
            .networks()
            .values()
            .map(|network| {
                let users = attachments.remove(network.id.as_str()).unwrap_or_default();
                let attached = joined(screen.locale, &users);
                ResourceRow {
                    id: network.id.clone(),
                    key: network.id.clone(),
                    cells: vec![
                        network.name.clone(),
                        network.driver.clone(),
                        network.scope.clone(),
                        attached.clone(),
                    ],
                    details: vec![
                        (
                            message(screen.locale, gui::GUI_DESKTOP_NAME),
                            network.name.clone(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_DRIVER),
                            network.driver.clone(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_SCOPE),
                            network.scope.clone(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_INTERNAL),
                            if network.internal {
                                gui::GUI_DESKTOP_YES.text(screen.locale)
                            } else {
                                gui::GUI_DESKTOP_NO.text(screen.locale)
                            }
                            .to_owned(),
                        ),
                        (
                            message(screen.locale, gui::GUI_DESKTOP_CONTAINERS),
                            attached,
                        ),
                    ],
                    status: None,
                    source: None,
                    action_target: network.name.clone(),
                    users,
                    references: None,
                    members: Vec::new(),
                    image: None,
                }
            })
            .collect(),
        ResourceKind::Compose => screen
            .state
            .compose_projects()
            .values()
            .map(|project| {
                let members = project
                    .containers
                    .iter()
                    .filter_map(|id| containers.get(id))
                    .collect::<Vec<_>>();
                let services = members
                    .iter()
                    .filter_map(|container| container.compose_service())
                    .collect::<std::collections::BTreeSet<_>>();
                let running = members
                    .iter()
                    .filter(|container| container.state == "running")
                    .count();
                ResourceRow {
                    id: project.name.clone(),
                    key: project.name.clone(),
                    cells: vec![
                        project.name.clone(),
                        services.len().to_string(),
                        running.to_string(),
                        members.len().to_string(),
                    ],
                    details: members
                        .iter()
                        .map(|container| {
                            (
                                SharedString::from(
                                    container
                                        .compose_service()
                                        .unwrap_or_else(|| container.id.as_str())
                                        .to_owned(),
                                ),
                                container.status.clone(),
                            )
                        })
                        .collect(),
                    status: None,
                    source: None,
                    action_target: project.name.clone(),
                    users: Vec::new(),
                    references: None,
                    members: members
                        .iter()
                        .map(|container| {
                            (
                                container.id.clone(),
                                container
                                    .compose_service()
                                    .unwrap_or_else(|| container.id.as_str())
                                    .to_owned(),
                            )
                        })
                        .collect(),
                    image: None,
                }
            })
            .collect(),
    }
}

fn container_name(container: &marsa_client::docker::ContainerSummary) -> String {
    container
        .names
        .first()
        .map(|name| name.trim_start_matches('/'))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| container.id.as_str())
        .to_owned()
}

fn split_reference(reference: Option<&str>) -> (Option<&str>, Option<&str>) {
    let Some(reference) = reference else {
        return (None, None);
    };
    if let Some((repository, digest)) = reference.rsplit_once('@') {
        return (Some(repository), Some(digest));
    }
    if let Some((repository, tag)) = reference.rsplit_once(':')
        && !tag.contains('/')
    {
        return (Some(repository), Some(tag));
    }
    (Some(reference), None)
}

fn joined(locale: Locale, values: &[String]) -> String {
    if values.is_empty() {
        gui::GUI_DESKTOP_NONE.text(locale).to_owned()
    } else {
        values.join(copy(locale, ", ", "، "))
    }
}

fn format_age(locale: Locale, created: i64) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let age = now.checked_sub(u64::try_from(created).ok()?)?;
    let (value, unit) = if age >= 86_400 {
        (age / 86_400, gui::GUI_DESKTOP_D.text(locale))
    } else if age >= 3_600 {
        (age / 3_600, gui::GUI_DESKTOP_H.text(locale))
    } else if age >= 60 {
        (age / 60, gui::GUI_DESKTOP_MIN.text(locale))
    } else {
        (age, gui::GUI_DESKTOP_S.text(locale))
    };
    Some(format!("{value} {unit}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_rows_aggregate_one_row_per_image_id() {
        assert_eq!(
            UsageBucket::classify(true, &[true, false]),
            UsageBucket::SomeUnused
        );
        assert_eq!(
            preferred_in_use_tag(&["nginx:latest".into(), "nginx:1".into()], &[true, false]),
            Some("nginx:latest")
        );
        let mut users = crate::projection::ImageUsers::default();
        users.insert("sha256:abc", "nginx:latest", "server".into());
        assert!(users.uses("abc", "nginx:latest"));
    }

    #[test]
    fn external_row_cannot_select_or_act_on_a_marsa_resource_with_the_same_name() {
        let row = ResourceRow {
            id: "database".into(),
            key: "database".into(),
            cells: vec!["database".into()],
            details: Vec::new(),
            status: None,
            action_target: "database".into(),
            users: Vec::new(),
            references: None,
            members: Vec::new(),
            source: None,
            image: None,
        };
        assert!(row.selected("database"));
        assert!(!row.actions(ResourceKind::Volumes).is_empty());
        assert_ne!(external_key("Lima", row.key()), row.key());
        assert!(!row.selected(&external_key("Lima", row.key())));
    }
}
