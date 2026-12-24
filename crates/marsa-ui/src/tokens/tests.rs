use std::{fs, path::Path};

use marsa_core::settings::{AccentColor, Theme};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

use super::{Appearance, ColorToken::*, Palette, Rgb};

#[test]
fn only_system_preference_follows_appearance_changes() {
    assert_eq!(
        Palette::resolve(Theme::System, Appearance::Light),
        Palette::Light
    );
    assert_eq!(
        Palette::resolve(Theme::System, Appearance::Dark),
        Palette::Dark
    );
    assert_eq!(
        Palette::resolve(Theme::Light, Appearance::Dark),
        Palette::Light
    );
    assert_eq!(
        Palette::resolve(Theme::Dark, Appearance::Light),
        Palette::Dark
    );
}

#[test]
fn text_and_status_colors_meet_aa() {
    use AccentColor::*;

    let accents = [MarsaBlue, Ocean, Fern, Coral, Amber, Violet];
    let text_surfaces = [
        Workspace,
        WorkspaceRail,
        BgCanvas,
        BgSurface,
        BgSidebar,
        BgElevated,
        BgSubtle,
        BgHover,
        BgPressed,
        BgCode,
        GlassRail,
        GlassControl,
        AccentSubtle,
    ];
    let status_pairs = [
        (StatusRunning, StatusRunningBg),
        (StatusStopped, StatusStoppedBg),
        (StatusPaused, StatusPausedBg),
        (StatusError, StatusErrorBg),
        (StatusWarning, StatusWarningBg),
        (StatusStarting, StatusStartingBg),
        (StatusError, BgPressed),
    ];

    for base in [Palette::Light, Palette::Dark] {
        for accent in accents {
            let palette = base.with_accent(accent);
            assert_eq!(palette.color(TerminalBlue), base.color(AccentDefault));
            assert_contrast(palette, TerminalBlue, BgCode, 4.5);
            for background in text_surfaces {
                for foreground in [
                    TextPrimary,
                    TextMuted,
                    StatusRunning,
                    StatusStopped,
                    StatusPaused,
                    StatusError,
                    StatusWarning,
                    StatusStarting,
                ] {
                    assert_contrast(palette, foreground, background, 4.5);
                }
                if accent == Coral {
                    for link in [AccentDefault, AccentHover, AccentPressed] {
                        assert_contrast(palette, link, background, 4.5);
                    }
                    assert_contrast(palette, AccentFocus, background, 3.);
                }
            }
            for (foreground, background) in status_pairs {
                assert_contrast(palette, foreground, background, 4.5);
            }
            for background in [AccentDefault, AccentHover, AccentPressed] {
                assert_contrast(palette, TextOnAccent, background, 4.5);
            }
            assert_contrast(palette, AccentDefault, AccentSubtle, 4.5);
            assert_contrast(palette, TextOnDanger, StatusError, 4.5);
            for background in [StatusWarning, StatusRunning, StatusStarting] {
                assert_contrast(palette, TextOnAccent, background, 4.5);
            }
        }
    }
}

#[test]
fn appearance_previews_keep_the_chosen_accent_and_brand_colors() {
    for accent in [
        AccentColor::default(),
        AccentColor::MarsaBlue,
        AccentColor::Fern,
    ] {
        let light = Palette::Light.with_accent(accent);
        let dark = Palette::Dark.with_accent(accent);
        assert_eq!(light.with_appearance(Appearance::Dark), dark);
        assert_eq!(dark.with_appearance(Appearance::Light), light);
        for token in [BrandCoral, BrandApricot, BrandInk] {
            assert_eq!(light.color(token), Palette::Light.color(token));
            assert_eq!(dark.color(token), Palette::Light.color(token));
        }
    }
}

#[test]
fn disk_usage_categories_meet_non_text_contrast() {
    for palette in [Palette::Light, Palette::Dark] {
        for category in [DiskImages, DiskContainers, DiskVolumes, DiskBuildCache] {
            assert_contrast(palette, category, BgElevated, 3.);
        }
    }
}

#[test]
fn desktop_rust_sources_use_color_tokens() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut violations = Vec::new();
    for root in ["marsa-ui/src", "marsa-gui/src"] {
        find_color_literals(&crates.join(root), &mut violations);
    }
    assert!(
        violations.is_empty(),
        "Use semantic colors:\n{}",
        violations.join("\n")
    );
}

#[test]
fn color_lint_distinguishes_source_from_protocol_data() {
    let source = r##"
        // rgb(0xffffff)
        /* rgba(0x112233ff) */
        let help = "use rgb() for CSS";
        fn color() -> gpui::Hsla { Rgb::from_channels(red, green, blue).into() }
        let fixed = rgb(0xffffff);
        let html = "<stop stop-color='#112233'/>";
        let channels = Rgb::from_channels(255, 127, 0);
        let raw = Hsla { h: 0., s: 0., l: 0., a: 1. };
    "##;
    let mut hits = Vec::new();
    color_literals(source.parse().unwrap(), &mut hits);
    assert_eq!(
        hits,
        [
            (6, "rgb"),
            (7, "hex color"),
            (8, "from_channels"),
            (9, "Hsla")
        ]
    );
}

fn find_color_literals(path: &Path, violations: &mut Vec<String>) {
    if path.is_dir() {
        if path.file_name().is_some_and(|name| name == "tokens") {
            return;
        }
        for entry in fs::read_dir(path).unwrap() {
            find_color_literals(&entry.unwrap().path(), violations);
        }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
        let source = fs::read_to_string(path).unwrap();
        let mut hits = Vec::new();
        color_literals(source.parse().unwrap(), &mut hits);
        for (line, name) in hits {
            violations.push(format!("{}:{line}: {name}", path.display()));
        }
    }
}

fn color_literals(stream: TokenStream, hits: &mut Vec<(usize, &'static str)>) {
    let mut tokens = stream.into_iter().peekable();
    while let Some(token) = tokens.next() {
        let kind = match &token {
            TokenTree::Group(group) => {
                color_literals(group.stream(), hits);
                None
            }
            TokenTree::Literal(literal) => literal
                .to_string()
                .split('#')
                .skip(1)
                .any(|tail| {
                    matches!(
                        tail.bytes().take_while(u8::is_ascii_hexdigit).count(),
                        3 | 4 | 6 | 8
                    )
                })
                .then_some("hex color"),
            TokenTree::Ident(ident) => match tokens.peek() {
                Some(TokenTree::Group(arguments)) => constructor(&ident.to_string(), arguments),
                _ => None,
            },
            TokenTree::Punct(_) => None,
        };
        if let Some(kind) = kind {
            hits.push((token.span().start().line, kind));
        }
    }
}

fn constructor(name: &str, arguments: &proc_macro2::Group) -> Option<&'static str> {
    match (name, arguments.delimiter()) {
        ("rgb", Delimiter::Parenthesis) => Some("rgb"),
        ("rgba", Delimiter::Parenthesis) => Some("rgba"),
        ("hsla", Delimiter::Parenthesis) => Some("hsla"),
        ("black" | "white", Delimiter::Parenthesis) => Some("fixed color"),
        ("from_channels", Delimiter::Parenthesis) => arguments
            .stream()
            .into_iter()
            .any(|token| matches!(token, TokenTree::Literal(_)))
            .then_some("from_channels"),
        ("Hsla" | "Rgba", Delimiter::Brace) => {
            let mut fields = arguments.stream().into_iter();
            if matches!(fields.next(), Some(TokenTree::Ident(field)) if matches!(field.to_string().as_str(), "h" | "s" | "l" | "r" | "g" | "b" | "a"))
                && matches!(fields.next(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':')
            {
                Some(if name == "Hsla" { "Hsla" } else { "Rgba" })
            } else {
                None
            }
        }
        _ => None,
    }
}

fn assert_contrast(
    palette: Palette,
    foreground: super::ColorToken,
    background: super::ColorToken,
    minimum: f64,
) {
    let foreground_luminance = luminance(palette.color(foreground));
    let background_luminance = luminance(palette.color(background));
    let contrast = (foreground_luminance.max(background_luminance) + 0.05)
        / (foreground_luminance.min(background_luminance) + 0.05);
    assert!(
        contrast >= minimum,
        "{palette:?} {foreground:?} on {background:?}: {contrast:.3} < {minimum}"
    );
}

// WCAG 2.2 relative luminance for sRGB.
fn luminance(color: Rgb) -> f64 {
    let [red, green, blue] = color.srgb().map(|channel| {
        let channel = f64::from(channel) / 255.;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[test]
fn exported_colors_match_the_default_desktop() {
    let css = include_str!("../../../../assets/brand/colors.css");
    for (base, selector) in [
        (Palette::Light, "[data-theme=\"light\"]"),
        (Palette::Dark, "[data-theme=\"dark\"]"),
    ] {
        let palette = base.with_accent(AccentColor::default());
        let section = css
            .split_once(selector)
            .unwrap()
            .1
            .split('}')
            .next()
            .unwrap();
        for (property, role) in [
            ("brand-coral", BrandCoral),
            ("brand-apricot", BrandApricot),
            ("brand-ink", BrandInk),
            ("surface", BgSurface),
            ("text", TextPrimary),
            ("accent", AccentDefault),
            ("hover", AccentHover),
            ("pressed", AccentPressed),
            ("focus", AccentFocus),
            ("subtle", AccentSubtle),
            ("on-accent", TextOnAccent),
        ] {
            let scope = if property.starts_with("brand-") {
                css.split('}').next().unwrap()
            } else {
                section
            };
            let [r, g, b] = palette.color(role).srgb();
            let declaration = format!("--marsa-{property}: #{r:02X}{g:02X}{b:02X};");
            assert!(scope.contains(&declaration), "{base:?}: {declaration}");
        }
    }
}

#[test]
fn custom_workspace_colours_preserve_state_and_contrast() {
    for base in [Palette::Light, Palette::Dark] {
        for raw in [
            [255; 3],
            [0; 3],
            [128; 3],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [252, 10, 190],
            [159, 41, 71],
        ] {
            let p = base.with_custom_accent(raw);
            for role in [
                BrandCoral,
                StatusError,
                StatusRunning,
                TerminalBlue,
                ChartNetwork,
            ] {
                assert_eq!(p.color(role), base.color(role));
            }
            for bg in [Workspace, WorkspaceRail, AccentSubtle, BgElevated] {
                for fg in [
                    AccentDefault,
                    AccentHover,
                    AccentPressed,
                    AccentFocus,
                    TextMuted,
                ] {
                    assert_contrast(p, fg, bg, 4.5);
                }
            }
            for bg in [AccentDefault, AccentHover, AccentPressed] {
                assert_contrast(p, TextOnAccent, bg, 4.5);
            }
            let rail = luminance(p.rail_tint(Some(raw)));
            let fg = luminance(p.color(TextMuted));
            assert!((rail.max(fg) + 0.05) / (rail.min(fg) + 0.05) >= 4.5);
        }
    }
}

#[test]
fn workspace_actions_have_visible_faces_and_readable_labels_in_both_appearances() {
    use marsa_core::settings::WorkspaceDesign::*;
    let contrast = |a, b| {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    for accent in [
        AccentColor::Coral,
        AccentColor::Ocean,
        AccentColor::Fern,
        AccentColor::Violet,
    ] {
        for base in [Palette::Light, Palette::Dark] {
            let p = base.with_accent(accent);
            let [face, ink] = p.workspace_action();
            let track = p.color(BorderControl);
            assert!(contrast(ink, track) >= 3.);
            assert!(contrast(track, p.color(Workspace)) >= 3.);
            for fill in [face, p.color(AccentHover), p.color(AccentPressed)] {
                assert!(contrast(ink, fill) >= 4.5, "{ink:?} on {fill:?}");
                for surface in [Workspace, WorkspaceRail] {
                    assert!(
                        contrast(fill, p.color(surface)) >= 3.,
                        "{fill:?} on {surface:?}"
                    );
                }
            }
            assert_eq!([face, ink], [p.color(AccentDefault), p.color(TextOnAccent)]);
            for design in [Lagoon, Studio, Tide, Harbor] {
                for bg in p.workspace_wash(design, None, false) {
                    assert!(
                        contrast(p.color(AccentFocus), bg) >= 3.,
                        "{design:?} {accent:?}"
                    );
                    assert!(contrast(p.color(TextMuted), bg) >= 4.5);
                }
            }
        }
    }
}

#[test]
fn preview_controls_and_navigation_keep_contrast_across_designs() {
    use marsa_core::settings::WorkspaceDesign::*;
    let ratio = |a: Rgb, b: Rgb| {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    for base in [Palette::Light, Palette::Dark] {
        for raw in [
            [0; 3],
            [255; 3],
            [125; 3],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 240, 0],
            [252, 10, 190],
        ] {
            let personal = base.with_custom_accent(raw);
            for p in [
                personal,
                base.with_accent(AccentColor::Coral),
                base.with_accent(AccentColor::Violet),
                base.with_accent(AccentColor::Ocean),
                base.with_accent(AccentColor::Fern),
            ] {
                let [face, ink] = p.workspace_action();
                assert!(ratio(face, ink) >= 4.5);
                for design in [Lagoon, Studio, Tide, Harbor] {
                    let nav = p;
                    for soft in [true, false] {
                        for bg in p.workspace_wash(design, Some(raw), soft) {
                            for role in [TextPrimary, TextMuted, StatusRunning] {
                                let measured = ratio(bg, nav.color(role));
                                assert!(
                                    measured >= 4.5,
                                    "{design:?} {base:?} {raw:?} {role:?} on {bg:?} gives {measured}"
                                );
                            }
                        }
                    }
                }
            }
        }
        for project in [None, Some("a"), Some("b"), Some("c"), Some("d")] {
            let [tile, ink, wash] = base.project_mark(project);
            assert!(ratio(tile, ink) >= 3.);
            for role in [TextPrimary, TextMuted, StatusError] {
                assert!(ratio(wash, base.color(role)) >= 4.5, "{role:?} on {wash:?}");
            }
        }
    }
}
