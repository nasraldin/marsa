//! Host settings validation and versioned TOML persistence format.

mod environment_appearance;
mod environment_monitoring;
mod maintenance_reviews;
mod network;

pub use environment_appearance::{EnvironmentAppearance, EnvironmentIcon};
pub use environment_monitoring::{ActivityRetention, EnvironmentMonitoring};
pub use maintenance_reviews::{MaintenanceReview, ReviewCadence, ReviewTarget};
mod preferences;
mod vm;
mod workspace;
pub use workspace::{
    BackgroundStyle, ContainerPreferences, LayoutKey, OverviewPreferences, PageCorners,
    WorkspaceDesign, WorkspacePreferences,
};

pub use network::{NetworkMode, NetworkSettings, ProxySettings};
pub use preferences::{
    AccentColor, AgentSettings, DisplaySettings, DownloadFormat, Language, LogBufferSize,
    LogSettings, NotificationSettings, OperateApproval, TelemetrySettings, TerminalFont, Theme,
    TimeFormat, UiFont, UiFontSize, UiSettings, UpdateChannel, UpdateSettings,
    valid_compose_template,
};
pub use vm::{DiskSettings, VmBackend, VmSettings};

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::container_config::MAX_CONFIG_SETS;
use crate::error::SettingsError;
use crate::paths::validate_directory;

/// Current schema written by the daemon.
pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

/// Upper bound on a settings document's UTF-8 byte length.
pub const MAX_SETTINGS_BYTES: usize = 256 * 1024;

/// Shared configuration settings stored in the daemon's TOML document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    schema_version: u32,
    /// Absolute host paths the user has chosen to share.
    pub shares: Vec<PathBuf>,
    /// Virtual machine settings.
    pub vm: VmSettings,
    /// Data disk limits and reclaim behavior.
    pub disk: DiskSettings,
    /// Guest network and proxy overrides.
    pub network: NetworkSettings,
    /// Application language and appearance.
    pub ui: UiSettings,
    /// Updater preferences.
    pub updates: UpdateSettings,
    /// Agent permission defaults.
    pub agents: AgentSettings,
    /// Local privacy settings.
    pub telemetry: TelemetrySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            shares: Vec::new(),
            vm: VmSettings::default(),
            disk: DiskSettings::default(),
            network: NetworkSettings::default(),
            ui: UiSettings::default(),
            updates: UpdateSettings::default(),
            agents: AgentSettings::default(),
            telemetry: TelemetrySettings::default(),
        }
    }
}

impl Settings {
    /// Deserializes, migrates and validates a local TOML configuration document.
    pub fn from_toml(document: &str) -> Result<Self, SettingsError> {
        check_size(document)?;
        let header: SchemaHeader = decode(document)?;
        let version = header.schema_version.unwrap_or(0);
        if version != 0 && version != i64::from(SETTINGS_SCHEMA_VERSION) {
            return Err(SettingsError::UnsupportedVersion(version));
        }

        let mut settings: Self = decode(document)?;
        if version == 0 {
            // The draft schema used the same fields without a required version key.
            settings.schema_version = SETTINGS_SCHEMA_VERSION;
        }
        settings.validate()?;
        Ok(settings)
    }

    /// Validates and serializes the configuration using the current schema.
    pub fn to_toml(&self) -> Result<String, SettingsError> {
        self.validate()?;
        let document = toml::to_string_pretty(self).map_err(|_| SettingsError::Encode)?;
        check_size(&document)?;
        Ok(document)
    }

    /// Checks settings values before the daemon applies or persists them.
    ///
    /// Host resource limits and share permissions are enforced when those resources are used.
    pub fn validate(&self) -> Result<(), SettingsError> {
        if self.schema_version != SETTINGS_SCHEMA_VERSION {
            return Err(SettingsError::UnsupportedVersion(i64::from(
                self.schema_version,
            )));
        }
        self.vm.validate()?;
        self.disk.validate()?;
        self.network.validate()?;
        let mut config_names = std::collections::HashSet::new();
        if self.ui.container_config_sets.len() > MAX_CONFIG_SETS
            || self
                .ui
                .container_config_sets
                .iter()
                .any(|set| !config_names.insert(set.name.to_lowercase()) || set.validate().is_err())
        {
            return Err(SettingsError::invalid(
                "ui.container_config_sets",
                "use unique names and valid, bounded container options",
            ));
        }
        if self.ui.environment_appearance.len() > 128
            || self.ui.environment_appearance.iter().any(|(key, entry)| {
                key.is_empty()
                    || key.len() > 4096
                    || key.chars().any(char::is_control)
                    || entry.name.trim().is_empty()
                    || entry.name.len() > 256
                    || entry.name.chars().any(char::is_control)
            })
        {
            return Err(SettingsError::invalid(
                "ui.environment_appearance",
                "use valid names and bounded identifiers",
            ));
        }
        if self.ui.environment_monitoring.len() > 128
            || self
                .ui
                .environment_monitoring
                .keys()
                .any(|key| key.is_empty() || key.len() > 4096 || key.chars().any(char::is_control))
        {
            return Err(SettingsError::invalid(
                "ui.environment_monitoring",
                "use valid, bounded environment identifiers",
            ));
        }
        if self.ui.maintenance_reviews.len() > 128
            || self
                .ui
                .maintenance_reviews
                .iter()
                .any(|(key, review)| !review.valid_for(key))
        {
            return Err(SettingsError::invalid(
                "ui.maintenance_reviews",
                "use a supported, bounded engine binding and schedule",
            ));
        }
        if self
            .ui
            .compose_template
            .as_deref()
            .is_some_and(|value| !valid_compose_template(value))
        {
            return Err(SettingsError::invalid(
                "ui.compose_template",
                "must be nonblank, at most 16 KiB, and contain no NUL bytes",
            ));
        }
        if self
            .shares
            .iter()
            .any(|path| path.to_str().is_none() || validate_directory(path).is_err())
        {
            return Err(SettingsError::invalid(
                "shares",
                "paths must be absolute, non-root UTF-8 paths without parent traversal or NUL bytes",
            ));
        }
        if self.telemetry.enabled {
            return Err(SettingsError::invalid(
                "telemetry.enabled",
                "must be false because telemetry is unavailable",
            ));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct SchemaHeader {
    schema_version: Option<i64>,
}

fn check_size(document: &str) -> Result<(), SettingsError> {
    if document.len() > MAX_SETTINGS_BYTES {
        return Err(SettingsError::TooLarge {
            limit: MAX_SETTINGS_BYTES,
        });
    }
    Ok(())
}

fn decode<T: serde::de::DeserializeOwned>(document: &str) -> Result<T, SettingsError> {
    toml::from_str(document).map_err(|error| {
        // Keep the parser's position but discard its source excerpt and untrusted strings.
        let offset = error.span().map_or(0, |span| span.start);
        let prefix = document.floor_char_boundary(offset.min(document.len()));
        let mut lines = document[..prefix].split('\n');
        let line = lines.clone().count();
        let column = lines.next_back().map_or(1, |line| line.chars().count() + 1);
        SettingsError::Decode { line, column }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_accent_uses_coral_and_explicit_choices_round_trip() {
        assert_eq!(Settings::default().ui.accent_color, AccentColor::Coral);
        let legacy = Settings::from_toml("[ui]\nlanguage = \"ar\"").unwrap();
        assert_eq!(legacy.ui.accent_color, AccentColor::Coral);

        for (value, expected) in [
            ("marsa_blue", AccentColor::MarsaBlue),
            ("ocean", AccentColor::Ocean),
            ("fern", AccentColor::Fern),
            ("coral", AccentColor::Coral),
            ("amber", AccentColor::Amber),
            ("violet", AccentColor::Violet),
        ] {
            let document = format!("[ui]\naccent_color = \"{value}\"");
            let settings = Settings::from_toml(&document).unwrap();
            assert_eq!(settings.ui.accent_color, expected);
            let saved = settings.to_toml().unwrap();
            assert!(saved.contains("accent_color"));
            assert_eq!(Settings::from_toml(&saved).unwrap(), settings);
        }
    }

    #[test]
    fn log_view_preferences_keep_old_defaults_and_round_trip() {
        let legacy = Settings::from_toml("[ui]\nlanguage = \"en-US\"").unwrap();
        assert_eq!(legacy.ui.logs.buffer.container_lines(), 8_000);
        assert_eq!(legacy.ui.logs.buffer.stack_lines(), 256);
        assert!(!legacy.ui.logs.local_timestamps);

        let settings = Settings::from_toml(
            "schema_version = 1\n[ui.logs]\nbuffer = \"compact\"\nlocal_timestamps = true",
        )
        .unwrap();
        assert_eq!(settings.ui.logs.buffer.container_lines(), 500);
        assert_eq!(settings.ui.logs.buffer.stack_lines(), 64);
        assert!(settings.ui.logs.local_timestamps);
        assert_eq!(
            Settings::from_toml(&settings.to_toml().unwrap()).unwrap(),
            settings
        );
        assert!(Settings::from_toml("[ui.logs]\nbuffer = \"unlimited\"").is_err());
    }

    #[test]
    fn container_config_sets_round_trip_and_validate_name_uniqueness() {
        let data = r#"
            [[ui.container_config_sets]]
            name = "Web"
            description = "Default web workload"
            [ui.container_config_sets.options]
            network = "bridge"
            restart = "unless_stopped"
            [[ui.container_config_sets.options.ports]]
            host = 8080
            container = 80
            protocol = "tcp"
        "#;
        let settings = Settings::from_toml(data).unwrap();
        assert_eq!(
            settings.ui.container_config_sets[0].options.ports[0].host,
            8080
        );
        assert_eq!(
            Settings::from_toml(&settings.to_toml().unwrap()).unwrap(),
            settings
        );
        assert!(Settings::from_toml(&format!("{data}{}", data.replace("Web", "web"))).is_err());
        assert!(Settings::from_toml(&data.replace("8080", "0")).is_err());
    }

    #[test]
    fn maintenance_schedules_round_trip_and_validate_the_engine_binding() {
        let document = r#"
            [ui.maintenance_reviews.marsa]
            cadence = "daily"
            target = { kind = "builtin" }

            [ui.maintenance_reviews."managed:ec12316b-2ae3-4a50-a253-f04962f76a8c"]
            cadence = "hourly"
            target = { kind = "managed_unix", socket = "/private/docker.sock", engine_id = "fixture-engine" }
        "#;
        let settings = Settings::from_toml(document).expect("supported schedules");
        assert_eq!(settings.ui.maintenance_reviews.len(), 2);
        assert_eq!(
            Settings::from_toml(&settings.to_toml().unwrap()).unwrap(),
            settings
        );
        assert!(
            !Settings::default()
                .to_toml()
                .unwrap()
                .contains("maintenance_reviews")
        );
        for (original, replacement) in [
            ("daily", "sometimes"),
            (
                "[ui.maintenance_reviews.marsa]",
                "[ui.maintenance_reviews.other]",
            ),
            (
                "managed:ec12316b-2ae3-4a50-a253-f04962f76a8c",
                "discovered:test",
            ),
            ("/private/docker.sock", "relative.sock"),
            ("fixture-engine", ""),
        ] {
            assert!(Settings::from_toml(&document.replace(original, replacement)).is_err());
        }
    }

    #[test]
    fn environment_monitoring_preserves_independent_policies_and_rejects_invalid_retention() {
        let document = r#"
            [ui.environment_monitoring."managed:example"]
            collect_activity = false
            activity_retention = "one_hour"
            check_image_updates = false
            show_volume_candidates = false

            [ui.environment_monitoring.marsa]
            notify_unhealthy = true
        "#;
        let settings = Settings::from_toml(document).unwrap();
        let local = settings.ui.environment_monitoring["marsa"];
        let external = settings.ui.environment_monitoring["managed:example"];
        assert!(local.notify_unhealthy && local.collect_activity && local.check_image_updates);
        assert!(!external.collect_activity && !external.check_image_updates);
        assert!(!external.show_volume_candidates && !external.notify_unhealthy);
        assert_eq!(external.activity_retention.hours(), 1);
        assert!(Settings::default().ui.environment_monitoring.is_empty());
        assert_eq!(
            Settings::from_toml(&settings.to_toml().unwrap()).unwrap(),
            settings
        );
        assert!(Settings::from_toml(&document.replace("one_hour", "unlimited")).is_err());
    }

    #[test]
    fn document_limit_is_checked_before_the_parser_runs() {
        let oversized = " ".repeat(MAX_SETTINGS_BYTES + 1);
        assert_eq!(
            Settings::from_toml(&oversized),
            Err(SettingsError::TooLarge {
                limit: MAX_SETTINGS_BYTES,
            }),
        );
    }

    #[test]
    fn decode_error_points_to_the_failing_line() {
        let error = Settings::from_toml("# تعليق\n[vm]\ncpus = \"invalid\"").unwrap_err();
        assert!(matches!(
            error,
            SettingsError::Decode { line: 3, column: 8 }
        ));
    }
}
