//! Compile-time compositions for the one Desktop. Neither a descriptor nor its
//! resolved page policy owns application state, a subscription or a renderer.
use marsa_ui::{
    TextKey, gui_keys as gui,
    preferences::{WorkspaceDesign as Id, WorkspacePreferences},
};

#[derive(Clone, Copy)]
pub(crate) struct Layout {
    pub id: Id,
    pub name: TextKey,
    pub description: TextKey,
    pub horizontal: bool,
    pub summary: bool,
    pub tabs: bool,
    pub wave: bool,
    pub gradient_angle: f32,
    pub navigation: Navigation,
    pub page: PagePolicy,
}

/// The placement of shared engine, command and navigation controls.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Navigation {
    Header,
    Sidebar,
    Integrated,
}

/// The preferred relationship between shared Overview sections. Narrow
/// windows, hidden sections and user-defined widths can change the fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum OverviewFlow {
    #[default]
    ListsBesideUsage,
    InventoryBand,
    ProjectShelf,
    ThreeColumns,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct PagePolicy {
    pub overview: OverviewFlow,
    pub summary: bool,
    pub tabs: bool,
    pub dense_header: bool,
    pub tint_projects: bool,
    pub project_meter: bool,
    pub raised_cards: bool,
    pub status_chip: bool,
}

impl PagePolicy {
    /// Resolve mutually exclusive summary and tab strips for both the inventory
    /// and its example in the style picker. A docked editor consumes page width.
    pub(crate) fn sections(
        self,
        options: WorkspacePreferences,
        available: f32,
        height: f32,
        large: bool,
        docked: bool,
        loaded: bool,
    ) -> (bool, bool) {
        let summary = self.summary
            && available >= if options.collapsed { 1320. } else { 1580. }
            && !large
            && height >= 720.
            && loaded
            && !options.show_id
            && !docked;
        (
            summary,
            self.tabs && !summary && available >= 1160. && !large,
        )
    }
}

impl Layout {
    const fn new(id: Id, name: TextKey, description: TextKey) -> Self {
        Self {
            id,
            name,
            description,
            horizontal: false,
            summary: false,
            tabs: false,
            wave: false,
            gradient_angle: 164.,
            navigation: Navigation::Header,
            page: PagePolicy {
                overview: OverviewFlow::ListsBesideUsage,
                summary: false,
                tabs: false,
                dense_header: false,
                tint_projects: false,
                project_meter: false,
                raised_cards: false,
                status_chip: false,
            },
        }
    }

    pub fn resolve(&self, options: &WorkspacePreferences) -> PagePolicy {
        let summary = self.summary && options.summary();
        PagePolicy {
            summary,
            overview: match self.page.overview {
                OverviewFlow::InventoryBand if !summary => OverviewFlow::ListsBesideUsage,
                flow => flow,
            },
            tabs: self.tabs,
            ..self.page
        }
    }

    pub fn icons_only(&self, width: f32, scaled: bool, routes: usize) -> bool {
        if self.horizontal {
            scaled || width < 1340. + routes.saturating_sub(11) as f32 * 124.
        } else {
            width < 1090.
        }
    }
}

const LAGOON: Layout = {
    let mut style = Layout::new(
        Id::Lagoon,
        gui::GUI_WORKSPACE_LAGOON,
        gui::GUI_STYLE_LAGOON_DESCRIPTION,
    );
    style.summary = true;
    style.page.overview = OverviewFlow::InventoryBand;
    style
};

const STUDIO: Layout = {
    let mut style = Layout::new(
        Id::Studio,
        gui::GUI_WORKSPACE_STUDIO,
        gui::GUI_STYLE_STUDIO_DESCRIPTION,
    );
    style.navigation = Navigation::Sidebar;
    style.tabs = true;
    // Keep all ten sample services visible at 1440 × 900 with the inset sheet.
    style.page.dense_header = true;
    style.page.raised_cards = true;
    style.page.overview = OverviewFlow::ProjectShelf;
    style.page.status_chip = true;
    style
};

const TIDE: Layout = {
    let mut style = Layout::new(
        Id::Tide,
        gui::GUI_WORKSPACE_TIDE,
        gui::GUI_STYLE_TIDE_DESCRIPTION,
    );
    style.horizontal = true;
    style.gradient_angle = 106.;
    style.wave = true;
    style.page.dense_header = true;
    style.page.tint_projects = true;
    style.page.overview = OverviewFlow::ThreeColumns;
    style.page.project_meter = true;
    style
};

const HARBOR: Layout = {
    let mut style = Layout::new(
        Id::Harbor,
        gui::GUI_STYLE_HARBOR,
        gui::GUI_STYLE_HARBOR_DESCRIPTION,
    );
    style.navigation = Navigation::Integrated;
    style.tabs = true;
    style.summary = true;
    style.gradient_angle = 138.;
    style.page.dense_header = true;
    style.page.project_meter = true;
    style
};

pub(crate) const ALL: &[Layout] = &[LAGOON, STUDIO, TIDE, HARBOR];

/// Resolve once at profile load. The caller can disclose a fallback without
/// deleting the unavailable layout's named overrides.
#[cfg(any(test, feature = "qualification"))]
pub(crate) fn restore(
    available: &[Layout],
    replacements: &[(Id, Id)],
    options: &mut WorkspacePreferences,
) -> bool {
    if available.iter().any(|l| l.id == options.design) {
        return false;
    }
    let replacement = replacements.iter().find_map(|&(old, new)| {
        (old == options.design && available.iter().any(|l| l.id == new)).then_some(new)
    });
    let fallback = available
        .iter()
        .find(|l| l.id == Id::default())
        .or_else(|| available.first());
    if let Some(id) = replacement {
        options.replace_design(id);
    } else if let Some(id) = fallback.map(|l| l.id) {
        options.select(id);
    }
    true
}

pub(crate) fn layout(id: Id) -> &'static Layout {
    #[cfg(feature = "qualification")]
    if let Id::Named(_) = id
        && let Some(test) = fixture().filter(|item| item.id == id)
    {
        return test;
    }
    ALL.iter().find(|l| l.id == id).unwrap_or(&HARBOR)
}

/// A fifth composition exercised by the qualification window only. It is never
/// included in the user picker, launch arguments or persisted discovery list.
#[cfg(feature = "qualification")]
pub(crate) fn fixture() -> Option<&'static Layout> {
    static SAMPLE: std::sync::OnceLock<Option<Layout>> = std::sync::OnceLock::new();
    SAMPLE
        .get_or_init(|| {
            let mut item = TIDE;
            item.id = Id::Named("sample".to_string().try_into().ok()?);
            item.tabs = true;
            item.page.status_chip = true;
            item.wave = false;
            Some(item)
        })
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use marsa_ui::{
        Locale, Palette,
        preferences::{AccentColor, Language, Theme},
    };

    #[test]
    fn samples_follow_the_same_summary_and_tab_breakpoints_as_the_inventory() {
        let mut o = WorkspacePreferences::default();
        o.select(Id::Harbor);
        o.set_summary(true);
        let policy = HARBOR.resolve(&o);
        let at =
            |width, height, large, docked| policy.sections(o, width, height, large, docked, true);
        assert_eq!(at(1440., 900., false, false), (false, true));
        assert_eq!(at(1600., 900., false, false), (true, false));
        assert_eq!(at(1600., 700., false, false), (false, true));
        assert_eq!(at(1600., 900., false, true), (false, true));
        assert_eq!(at(1600., 900., true, false), (false, false));
        assert_eq!(at(960., 600., false, false), (false, false));
    }

    #[test]
    fn independently_register_change_remove_and_replace_a_layout() {
        let mut options = WorkspacePreferences::decode(br#"{"design":"sample","language":"ar","theme":"dark","accent":"ocean","compact":true}"#).unwrap();
        let sample = Layout {
            id: options.design,
            horizontal: true,
            ..STUDIO
        };
        let mut extra = ALL.to_vec();
        extra.push(sample);
        assert!(!restore(&extra, &[], &mut options));
        let found = extra.iter().find(|s| s.id == options.design).unwrap();
        assert!(found.resolve(&options).tabs);
        assert!(!found.name.text(Locale::Arabic).is_empty());
        assert!(found.icons_only(1250., false, 11));
        assert!(found.icons_only(1400., false, 13));
        assert!(!found.icons_only(1400., false, 11));
        assert_ne!(
            Palette::Dark.workspace_wash(found.id, None, false),
            Palette::Light.workspace_wash(found.id, None, false)
        );
        options.set_collapsed(true);
        options.select(Id::Lagoon);
        options.set_summary(false);
        assert_eq!(
            LAGOON.resolve(&options).overview,
            OverviewFlow::ListsBesideUsage
        );
        options.select(sample.id);
        assert!(options.collapsed);
        let stored = options.encode().unwrap();
        assert!(restore(ALL, &[], &mut options));
        assert_eq!(options.design, Id::Harbor);
        let mut replaced = WorkspacePreferences::decode(&stored).unwrap();
        assert!(restore(ALL, &[(sample.id, Id::Tide)], &mut replaced));
        assert_eq!(replaced.design, Id::Tide);
        assert!(replaced.collapsed);
        let mut existing = replaced;
        existing.set_collapsed(false);
        existing.select(sample.id);
        assert!(restore(ALL, &[(sample.id, Id::Tide)], &mut existing));
        assert!(!existing.collapsed);
        for mut state in [options, replaced] {
            assert!(state.compact);
            assert_eq!(
                (state.language, state.theme, state.accent),
                (Language::Arabic, Theme::Dark, AccentColor::Ocean)
            );
            state.select(Id::Lagoon);
            assert!(!state.summary());
            state.select(sample.id);
            assert!(state.collapsed);
        }
    }

    #[test]
    fn discovery_and_capabilities_keep_unrelated_settings_intact() {
        for (i, item) in ALL.iter().enumerate() {
            assert!(!ALL[..i].iter().any(|l| l.id == item.id));
            assert_eq!(layout(item.id).id, item.id);
            let mut prefs = WorkspacePreferences::default();
            prefs.select(item.id);
            assert_eq!(item.id.recommends_icons(), prefs.collapsed);
            prefs.set_summary(true);
            assert_eq!(item.resolve(&prefs).summary, item.summary);
            assert!(prefs.summary());
        }
    }
}
