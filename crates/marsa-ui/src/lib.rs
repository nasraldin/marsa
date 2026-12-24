//! Shared interface components, themes, and localization.

pub mod tokens;

pub use tokens::{ColorToken, Palette};

#[cfg(target_os = "macos")]
mod platform;

#[cfg(target_os = "macos")]
pub mod components;

#[cfg(target_os = "macos")]
pub mod direction;

#[cfg(target_os = "macos")]
pub mod locale_format;

#[cfg(target_os = "macos")]
rust_i18n::i18n!("../../locales/components");

#[cfg(target_os = "macos")]
mod assets;

#[cfg(target_os = "macos")]
pub use assets::{MARSA_MARK, brand_mark_for_source, is_brand_mark, workspace_logo};

#[cfg(target_os = "macos")]
pub use {
    gpui,
    gpui_base::{DialogClose, FocusTrapElement},
    gpui_component,
    marsa_l10n::{Locale, TextKey, keys as gui_keys},
    platform::{run, show_workspace},
    vt100,
};

/// Typed preferences shared with the daemon.
pub mod preferences {
    pub use marsa_core::settings::{
        AccentColor, ActivityRetention, BackgroundStyle, ContainerPreferences, DisplaySettings,
        DownloadFormat, EnvironmentAppearance, EnvironmentIcon, EnvironmentMonitoring, Language,
        LayoutKey, LogBufferSize, LogSettings, MaintenanceReview, NetworkMode,
        NotificationSettings, OperateApproval, OverviewPreferences, PageCorners, ReviewCadence,
        ReviewTarget, Settings, TerminalFont, Theme, TimeFormat, UiFont, UiFontSize, UpdateChannel,
        VmBackend, WorkspaceDesign, WorkspacePreferences, valid_compose_template,
    };
}

/// Run a native measurement with the same assets and components as the desktop.
#[cfg(all(target_os = "macos", feature = "qualification"))]
pub fn run_qualification(start: impl FnOnce(&mut gpui::App) + 'static) {
    let app =
        gpui::Application::with_platform(std::rc::Rc::new(gpui_macos::MacPlatform::new(false)))
            .with_assets(assets::MarsaAssets);
    let app = if std::env::var_os("MARSA_BENCH_VISIBLE").is_some() {
        app
    } else {
        app.with_windowing(gpui::WindowingRequest::Headless)
    };
    app.run(|cx| {
        if let Err(error) = assets::register_fonts(cx) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        gpui_component::init(cx);
        direction::init(Locale::EnglishUs, cx);
        cx.set_reduce_motion(true);
        start(cx);
    });
}
