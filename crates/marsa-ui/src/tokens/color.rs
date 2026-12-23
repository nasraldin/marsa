//! Marsa brand colors and theme-aware sRGB roles.

use marsa_core::settings::AccentColor;

use super::Palette;

/// An opaque sRGB design color.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb(u32);

impl Rgb {
    /// Decode sRGB channel values supplied by a protocol such as terminal SGR.
    pub const fn from_channels(red: u8, green: u8, blue: u8) -> Self {
        Self(u32::from_be_bytes([0, red, green, blue]))
    }

    /// Red, green and blue bytes in sRGB order.
    pub const fn srgb(self) -> [u8; 3] {
        let [_, red, green, blue] = self.0.to_be_bytes();
        [red, green, blue]
    }
}

#[cfg(target_os = "macos")]
impl From<Rgb> for gpui::Hsla {
    fn from(color: Rgb) -> Self {
        gpui::rgb(color.0).into()
    }
}

/// Foreground, surface, control, and data visualization roles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ColorToken {
    /// Flat workspace behind resource rows.
    Workspace,
    /// Persistent navigation and group headings.
    WorkspaceRail,
    /// Fine rules between adjacent data rows.
    WorkspaceRule,
    /// `bg/canvas`
    BgCanvas,
    /// `bg/surface`
    BgSurface,
    /// `bg/sidebar`
    BgSidebar,
    /// `bg/elevated`
    BgElevated,
    /// `bg/subtle`
    BgSubtle,
    /// `bg/hover`
    BgHover,
    /// `bg/pressed`
    BgPressed,
    /// `bg/code`
    BgCode,
    /// `glass/rail`.
    GlassRail,
    /// `glass/control`.
    GlassControl,
    /// `glass/edge`.
    GlassEdge,
    /// `text/primary`
    TextPrimary,
    /// `text/muted`
    TextMuted,
    /// `text/on-danger`
    TextOnDanger,
    /// `text/on-accent`
    TextOnAccent,
    /// `border/subtle`
    BorderSubtle,
    /// `border/control`
    BorderControl,
    /// `accent/default`
    AccentDefault,
    /// `accent/hover`
    AccentHover,
    /// `accent/pressed`
    AccentPressed,
    /// `accent/subtle`
    AccentSubtle,
    /// `accent/focus`
    AccentFocus,
    /// `status/running`
    StatusRunning,
    /// `status/stopped`
    StatusStopped,
    /// `status/paused`
    StatusPaused,
    /// `status/error`
    StatusError,
    /// `status/warning`
    StatusWarning,
    /// `status/starting`
    StatusStarting,
    /// `status/running-bg`
    StatusRunningBg,
    /// `status/stopped-bg`
    StatusStoppedBg,
    /// `status/paused-bg`
    StatusPausedBg,
    /// `status/error-bg`
    StatusErrorBg,
    /// `status/warning-bg`
    StatusWarningBg,
    /// `status/starting-bg`
    StatusStartingBg,
    /// `source/api`
    SourceApi,
    /// `source/db`
    SourceDb,
    /// `source/cache`
    SourceCache,
    /// `chart/cpu`
    ChartCpu,
    /// `chart/memory`
    ChartMemory,
    /// `chart/network`
    ChartNetwork,
    /// `chart/disk`
    ChartDisk,
    /// Image storage in the disk usage chart.
    DiskImages,
    /// Container storage in the disk usage chart.
    DiskContainers,
    /// Volume storage in the disk usage chart.
    DiskVolumes,
    /// Build cache storage in the disk usage chart.
    DiskBuildCache,
    /// ANSI blue (indices 4 and 12) in logs and terminal output.
    TerminalBlue,
    /// `overlay/scrim`
    OverlayScrim,
    /// `brand/coral` for the upper surface of the manta.
    BrandCoral,
    /// `brand/apricot` for the underside.
    BrandApricot,
    /// `brand/ink` for the eyes and the light-background wordmark.
    BrandInk,
}

/// Deep, bright and tint stops for controls. The logo keeps its original colors.
pub const fn accent_swatch(color: AccentColor) -> [Rgb; 3] {
    let (dark, bright, tint) = match color {
        AccentColor::MarsaBlue => (0x085aa6, 0x7cc4ff, 0xdceeff),
        AccentColor::Ocean => (0x00576c, 0x73deee, 0xddf3fa),
        AccentColor::Fern => (0x2a5925, 0xafe287, 0xe8f4df),
        AccentColor::Coral => (0xa4361d, 0xffa385, 0xffede6),
        AccentColor::Amber => (0x754604, 0xf9d58a, 0xfff0d5),
        AccentColor::Violet => (0x693589, 0xdbb7ff, 0xf2e8fc),
    };
    [Rgb(dark), Rgb(bright), Rgb(tint)]
}

const fn mix_rgb(base: u32, tint: u32, percent: u32) -> Rgb {
    let red = blend_channel(base >> 16 & 255, tint >> 16 & 255, percent);
    let green = blend_channel(base >> 8 & 255, tint >> 8 & 255, percent);
    let blue = blend_channel(base & 255, tint & 255, percent);
    Rgb(red << 16 | green << 8 | blue)
}

const fn blend_channel(base: u32, tint: u32, percent: u32) -> u32 {
    (base * (100 - percent) + tint * percent) / 100
}

impl Palette {
    /// Preserve hue while bounding light-theme and dark-theme extremes.
    /// Constraining all channels keeps the results valid even at zero saturation.
    pub fn with_custom_accent(self, [r, g, b]: [u8; 3]) -> Self {
        let raw = Rgb::from_channels(r, g, b);
        let stops = [
            mix_rgb(raw.0, 0, 65),
            mix_rgb(raw.0, 0xffffff, 77),
            mix_rgb(raw.0, 0xffffff, 93),
        ];
        Self::Personal(
            if self.is_dark() {
                super::Appearance::Dark
            } else {
                super::Appearance::Light
            },
            stops,
        )
    }

    /// Keep the sidebar text on a predictable surface under any user tint.
    pub fn rail_tint(self, custom: Option<[u8; 3]>) -> Rgb {
        match custom {
            None => self.color(ColorToken::AccentSubtle),
            Some([r, g, b]) => mix_rgb(
                self.color(ColorToken::BgSidebar).0,
                Rgb::from_channels(r, g, b).0,
                if self.is_dark() { 9 } else { 6 },
            ),
        }
    }

    /// Returns the sRGB color for a role in the active palette.
    pub const fn color(self, role: ColorToken) -> Rgb {
        let stops = match self {
            Self::Personal(_, stops) => Some(stops),
            Self::Custom(_, accent) => Some(accent_swatch(accent)),
            _ => None,
        };
        if let Some([deep, bright, tint]) = stops {
            let dark = self.is_dark();
            match role {
                ColorToken::AccentDefault | ColorToken::AccentFocus => {
                    return if dark { bright } else { deep };
                }
                ColorToken::AccentHover => {
                    return if dark {
                        mix_rgb(bright.0, 0xffffff, 15)
                    } else {
                        mix_rgb(deep.0, 0, 10)
                    };
                }
                ColorToken::AccentPressed => {
                    return if dark {
                        mix_rgb(bright.0, deep.0, 15)
                    } else {
                        mix_rgb(deep.0, 0, 20)
                    };
                }
                ColorToken::AccentSubtle => {
                    return if dark {
                        mix_rgb(
                            0x192337,
                            bright.0,
                            if matches!(self, Self::Personal(..)) {
                                13
                            } else {
                                20
                            },
                        )
                    } else {
                        tint
                    };
                }
                ColorToken::GlassRail => {
                    return if dark {
                        mix_rgb(0x192337, bright.0, 11)
                    } else {
                        mix_rgb(0xfbfdff, tint.0, 65)
                    };
                }
                ColorToken::GlassControl => {
                    return if dark {
                        mix_rgb(0x192337, bright.0, 16)
                    } else {
                        mix_rgb(0xfbfdff, tint.0, 40)
                    };
                }
                ColorToken::GlassEdge => {
                    return if dark {
                        mix_rgb(0x192337, bright.0, 42)
                    } else {
                        mix_rgb(0xd5e1f0, deep.0, 22)
                    };
                }
                _ => {}
            }
        }
        let (light, dark) = match role {
            ColorToken::Workspace => (0xffffff, 0x141c2a),
            ColorToken::WorkspaceRail => (0xf3f6fb, 0x1e293c),
            ColorToken::WorkspaceRule => (0xe9edf3, 0x2a3549),
            ColorToken::BgCanvas => (0xe2eaf6, 0x0b1220),
            ColorToken::BgSurface => (0xf4f7fc, 0x101827),
            ColorToken::BgSidebar => (0xedf3fc, 0x192337),
            ColorToken::BgElevated => (0xfbfdff, 0x1b273a),
            ColorToken::BgSubtle => (0xe7eff9, 0x26354a),
            ColorToken::BgHover => (0xe7ebf4, 0x282f42),
            ColorToken::BgPressed => (0xe0e6f3, 0x30394b),
            ColorToken::BgCode => (0xedf3fa, 0x111a29),
            ColorToken::GlassRail => (0xf1f8ff, 0x1c2d45),
            ColorToken::GlassControl => (0xf6fbff, 0x23364f),
            ColorToken::GlassEdge => (0xb3cce8, 0x4c6c8e),
            ColorToken::TextPrimary => (0x171c2b, 0xeff2fa),
            ColorToken::TextMuted => (0x4c5870, 0xbac3d6),
            ColorToken::TextOnDanger => (0xffffff, 0x230b12),
            ColorToken::TextOnAccent => (0xffffff, 0x06203a),
            ColorToken::BorderSubtle => (0xd5e1f0, 0x35455f),
            ColorToken::BorderControl => (0x758198, 0x73829e),
            ColorToken::AccentDefault => (0x0a66ba, 0x7cc4ff),
            ColorToken::AccentHover => (0x085aa6, 0xa3d5ff),
            ColorToken::AccentPressed => (0x064e92, 0x5faef2),
            ColorToken::AccentSubtle => (0xdceeff, 0x1b3a5c),
            ColorToken::AccentFocus => (0x0c73d0, 0x8ccbff),
            ColorToken::StatusRunning => (0x176344, 0x8ccfb1),
            ColorToken::StatusStopped => (0x525d74, 0xbdc6da),
            ColorToken::StatusPaused => (0x794c0f, 0xf2c07e),
            ColorToken::StatusError => (0x9f2947, 0xffb0c2),
            ColorToken::StatusWarning => (0x794c0f, 0xf2c07e),
            ColorToken::StatusStarting => (0x0b5fb0, 0x9cceff),
            ColorToken::StatusRunningBg => (0xe8f3ed, 0x223830),
            ColorToken::StatusStoppedBg => (0xebeef5, 0x2c3446),
            ColorToken::StatusPausedBg => (0xfaeedd, 0x412f25),
            ColorToken::StatusErrorBg => (0xfbeaf0, 0x412637),
            ColorToken::StatusWarningBg => (0xfaeedd, 0x412f25),
            ColorToken::StatusStartingBg => (0xe4f0fd, 0x1f3550),
            ColorToken::SourceApi => (0x0b5fb0, 0x9cceff),
            ColorToken::SourceDb => (0x5d4095, 0xd0bdf8),
            ColorToken::SourceCache => (0x89460e, 0xffbe90),
            ColorToken::ChartCpu => (0x0a66ba, 0x7cc4ff),
            ColorToken::ChartMemory => (0x62449c, 0xc6b3f3),
            ColorToken::ChartNetwork => (0x146769, 0x80cdc8),
            ColorToken::ChartDisk => (0x89460e, 0xefb480),
            ColorToken::DiskImages => (0x278fe0, 0x3da9fc),
            ColorToken::DiskContainers => (0x1d9a59, 0x2ecc71),
            ColorToken::DiskVolumes => (0xbf7913, 0xf5a623),
            ColorToken::DiskBuildCache => (0x9b67ff, 0x9b67ff),
            ColorToken::TerminalBlue => (0x0a66ba, 0x7cc4ff),
            ColorToken::OverlayScrim => (0x172039, 0x070a11),
            ColorToken::BrandCoral => return Rgb(0xfe7550),
            ColorToken::BrandApricot => return Rgb(0xfecc8b),
            ColorToken::BrandInk => return Rgb(0x08152a),
        };
        Rgb(if self.is_dark() { dark } else { light })
    }
}

/// The dialog shadow used on elevated panels in both appearances.
pub const DIALOG_ELEVATION: Elevation = Elevation {
    offset_y: 12.,
    blur: 32.,
};

/// The geometry of a shadow cast below a raised surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elevation {
    /// Downward offset in logical pixels.
    pub offset_y: f32,
    /// Blur radius in logical pixels.
    pub blur: f32,
}

#[cfg(target_os = "macos")]
impl Elevation {
    /// Builds the shadow for a GPUI element.
    pub fn shadow(self) -> gpui::BoxShadow {
        let mut shadow = gpui::BoxShadow::new(
            gpui::px(0.),
            gpui::px(self.offset_y),
            gpui::rgba(0x03121740).into(),
        );
        shadow.blur_radius = gpui::px(self.blur);
        shadow
    }
}

impl Palette {
    /// Native shell stops. Even the brightest custom wash stays behind opaque data.
    pub fn workspace_wash(
        self,
        design: marsa_core::settings::WorkspaceDesign,
        custom: Option<[u8; 3]>,
        softer: bool,
    ) -> [Rgb; 2] {
        use marsa_core::settings::WorkspaceDesign::*;
        let (start, end) = match (design, self.is_dark()) {
            (Lagoon, false) => (0xeff0fc, 0xe5eff8),
            (Lagoon, true) => (0x202239, 0x111b2a),
            (Studio, false) => (0xe4e6fa, 0xdfe3f5),
            (Studio, true) => (0x171b32, 0x3d3267),
            (Harbor | Named(_), false) => (0xffe7da, 0xe2eafa),
            (Harbor | Named(_), true) => (0x352536, 0x122338),
            (Tide, false) => (0xffdccd, 0xdddeff),
            (Tide, true) => (0x442936, 0x1b2544),
        };
        // A black tint on the light Tide stop sets the contrast bound.
        let amount = 8;
        let start = match (custom, self) {
            (Some([r, g, b]), _) => mix_rgb(start, Rgb::from_channels(r, g, b).0, amount),
            (None, Self::Custom(_, AccentColor::Coral)) => Rgb(start),
            _ => mix_rgb(start, self.color(ColorToken::AccentDefault).0, amount),
        };
        let first = if softer {
            mix_rgb(start.0, end, 60)
        } else {
            start
        };
        [first, Rgb(end)]
    }

    /// A high-chroma control face paired with dark text, distinct from artwork.
    pub fn workspace_action(self) -> [Rgb; 2] {
        let face = match self {
            Self::Custom(_, AccentColor::Coral) => Rgb(0xff845e),
            _ => self
                .with_appearance(super::Appearance::Dark)
                .color(ColorToken::AccentDefault),
        };
        [face, Rgb(0x141428)]
    }

    /// Stable project identity. Tile, readable glyph and faint group wash.
    pub fn project_mark(self, name: Option<&str>) -> [Rgb; 3] {
        let index = name.map(|s| s.bytes().fold(0u8, u8::wrapping_add) % 4);
        let (tile, ink) = match index {
            None => (0xffcd8d, 0x603409),
            Some(0) => (0xbba9ff, 0x392678),
            Some(1) => (0x8fd5fc, 0x143d67),
            Some(2) => (0xffacac, 0x732037),
            _ => (0x7adbc9, 0x12433c),
        };
        [
            Rgb(tile),
            Rgb(ink),
            mix_rgb(
                self.color(ColorToken::Workspace).0,
                tile,
                if self.is_dark() { 16 } else { 23 },
            ),
        ]
    }

    /// The lifecycle ring uses independent categorical colours on an ink surface.
    pub fn lifecycle_arc(index: usize) -> Rgb {
        Rgb([0x65e3c0, 0xffc47e, 0xa6acdc, 0x77caff, 0xf3a4df]
            .get(index)
            .copied()
            .unwrap_or(0xa6acdc))
    }
}
