//! Build the environment picker on demand, so a changing usage sample never
//! rebuilds the list of endpoints. Input and focus stay with the native menu.
use super::*;
use marsa_client::api::EngineState;
use marsa_ui::{
    Locale, Palette,
    gpui::{App, Entity, WeakEntity},
    gpui_component::menu::PopupMenu,
};

pub(super) fn menu(
    owner: Entity<Desktop>,
    menu: PopupMenu,
    window: &Window,
    cx: &App,
) -> PopupMenu {
    let desktop = owner.read(cx);
    let desktop_entity = owner.downgrade();
    let (locale, palette) = (desktop.locale, desktop.palette);
    let current = desktop.environment.read(cx);
    let engine = desktop.context_engine(cx);
    let system = desktop.system.read(cx);
    let mut local_name = system.environment_presentation(None).0;
    if local_name == "Marsa" {
        local_name = gui::GUI_DESKTOP_MARSA.text(locale).into();
    }
    let local_state = desktop.engine();
    let width = ui_size(308.)
        .to_pixels(window.rem_size())
        .min(window.viewport_size().width - px(32.));
    let mut menu = menu
        .accessibility_label(gui::GUI_SETTINGS_ENVIRONMENTS.text(locale))
        .min_w(width)
        .max_w(width)
        .max_h((window.viewport_size().height - px(132.)).min(px(464.)))
        .scrollable(true);

    let make_item =
        |choice: Environment, name: String, path: &'static str, state: Option<EngineState>| {
            let selected = choice.same_identity(current);
            let text = if choice.includes_marsa() {
                status::text(locale, state)
            } else {
                match state {
                    Some(EngineState::Ready) => gui::GUI_ENVIRONMENT_CONNECTED.text(locale),
                    Some(EngineState::Starting) => gui::GUI_ENVIRONMENT_CHECKING.text(locale),
                    _ => gui::GUI_DESKTOP_UNAVAILABLE.text(locale),
                }
            };
            let row = Choice {
                name,
                path,
                state,
                text,
                selected,
            };
            row.item(locale, palette, choice, desktop_entity.clone())
        };
    menu = menu.item(make_item(
        Environment::Marsa,
        local_name,
        marsa_ui::MARSA_MARK,
        local_state,
    ));
    for workspace in desktop.external_inventory.iter() {
        let (name, icon) = system.environment_presentation(Some(workspace));
        let path = workspace_mark(workspace, &name, icon);
        let state = if current.includes_external(workspace) {
            engine
        } else if workspace.reachable {
            Some(EngineState::Ready)
        } else {
            Some(EngineState::Failed)
        };
        menu = menu.item(make_item(
            Environment::from(workspace.as_ref()),
            name,
            path,
            state,
        ));
    }
    #[cfg(feature = "qualification")]
    if desktop.services.is_none() && std::env::var("MARSA_REVIEW").as_deref() == Ok("gallery") {
        // The native gallery has no Docker endpoints. Exercise provider marks
        // and an offline row without discovering the owner's environments.
        for (name, state) in [
            ("Lima · docker", EngineState::Ready),
            ("Podman", EngineState::Failed),
        ] {
            let path = crate::screens::external_inventory::provider_mark(
                name,
                None,
                false,
                "icons/server.svg",
            );
            let choice = Environment::External {
                name: name.into(),
                address: format!("fixture-{name}"),
            };
            menu = menu.item(make_item(choice, name.to_owned(), path, Some(state)));
        }
    }
    let desktop = desktop_entity.clone();
    let manage = gui::GUI_ENVIRONMENT_MANAGE.text(locale);
    menu.separator().item(
        PopupMenuItem::element(move |_, _| {
            row(locale)
                .flex_1()
                .px_1()
                .gap_3()
                .min_h(px(40.))
                .child(
                    row(locale).w(px(32.)).justify_center().child(
                        svg()
                            .path("icons/settings-2.svg")
                            .size(px(21.))
                            .text_color(color(palette, ColorToken::TextPrimary)),
                    ),
                )
                .child(
                    align(
                        div()
                            .flex_1()
                            .text_size(ui_size(14.))
                            .font_weight(FontWeight::MEDIUM),
                        locale,
                    )
                    .child(manage),
                )
                .child(
                    marsa_ui::gpui_component::Icon::default()
                        .path(marsa_ui::direction::NEXT_ICON)
                        .size(px(16.))
                        .text_color(color(palette, ColorToken::TextMuted)),
                )
        })
        .accessibility_label(manage)
        .on_click(move |_, _, cx| {
            let _ = desktop.update(cx, |desktop, cx| desktop.open_contexts(cx));
        }),
    )
}

struct Choice {
    name: String,
    path: &'static str,
    state: Option<EngineState>,
    text: &'static str,
    selected: bool,
}

impl Choice {
    fn item(
        self,
        locale: Locale,
        palette: Palette,
        picked: Environment,
        desktop: WeakEntity<Desktop>,
    ) -> PopupMenuItem {
        let Self {
            name,
            path,
            state,
            text,
            selected,
        } = self;
        let name = crate::screens::common::technical(&name);

        let accessible = if selected {
            format!("{name}. {text}. {}", gui::GUI_STYLE_SELECTED.text(locale))
        } else {
            format!("{name}. {text}")
        };
        PopupMenuItem::element(move |_, _| {
            let tone = color(palette, status::themes(state).0);
            row(locale)
                .flex_1()
                .min_w_0()
                .gap_3()
                .px_1()
                .py_2()
                .child(engine_mark(
                    path,
                    32.,
                    Some(color(palette, ColorToken::TextPrimary)),
                ))
                .child(
                    align(div().flex().flex_col().min_w_0().flex_1(), locale)
                        .child(
                            div()
                                .truncate()
                                .text_size(ui_size(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(name.clone()),
                        )
                        .child(
                            row(locale)
                                .gap_1()
                                .text_size(ui_size(12.))
                                .text_color(tone)
                                .children(status::engine_symbol(state).map(|symbol| {
                                    svg().path(symbol).size(px(13.)).text_color(tone)
                                }))
                                .child(text),
                        ),
                )
                .children(selected.then(|| crate::desktop::appearance::selection_mark(palette)))
        })
        .accessibility_label(accessible)
        .on_click(move |_, _, cx| {
            let _ = desktop.update(cx, |desktop, cx| {
                desktop.select_environment(picked.clone(), cx)
            });
        })
    }
}
