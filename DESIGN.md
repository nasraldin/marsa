---
name: "Marsa desktop preview V3"
description: "Four compositions of one opt-in native shell for Containers, pending owner approval."
colors:
  brand-coral: "#FE7550"
  brand-apricot: "#FECC8B"
  brand-ink: "#08152A"
  accent-default: "#A4361D"
  accent-default-dark: "#FFA385"
  accent-hover: "#93301A"
  accent-hover-dark: "#FFB097"
  accent-pressed: "#832B17"
  accent-pressed-dark: "#F19275"
  accent-subtle: "#FFEDE6"
  accent-subtle-dark: "#473C46"
  text-on-accent: "#FFFFFF"
  text-on-accent-dark: "#06203A"
  lagoon-start: "#E9F1F7"
  lagoon-end: "#E0EDF4"
  lagoon-start-dark: "#20344A"
  lagoon-end-dark: "#182B3C"
  studio-start: "#ECEEF8"
  studio-end: "#E3E7F4"
  studio-start-dark: "#212B40"
  studio-end-dark: "#313550"
  harbor-start: "#FFECE1"
  harbor-end: "#E5EEF8"
  harbor-start-dark: "#39303D"
  harbor-end-dark: "#1C2E46"
  tide-start: "#FFE6D4"
  tide-end: "#E5E7FB"
  tide-start-dark: "#412F39"
  tide-end-dark: "#252F4C"
  workspace: "#FFFFFF"
  workspace-dark: "#141C2A"
  workspace-rail: "#F3F6FB"
  workspace-rail-dark: "#1E293C"
  workspace-rule: "#E9EDF3"
  workspace-rule-dark: "#2A3549"
  bg-canvas: "#E2EAF6"
  bg-canvas-dark: "#0B1220"
  bg-hover: "#E7EBF4"
  bg-hover-dark: "#282F42"
  bg-pressed: "#E0E6F3"
  bg-pressed-dark: "#30394B"
  text-primary: "#171C2B"
  text-primary-dark: "#EFF2FA"
  text-muted: "#4C5870"
  text-muted-dark: "#BAC3D6"
  border-control: "#758198"
  border-control-dark: "#73829E"
  status-running: "#176344"
  status-running-dark: "#8CCFB1"
  status-stopped: "#525D74"
  status-stopped-dark: "#BDC6DA"
  status-paused: "#794C0F"
  status-paused-dark: "#F2C07E"
  status-starting: "#0B5FB0"
  status-starting-dark: "#9CCEFF"
  status-error: "#9F2947"
  status-error-dark: "#FFB0C2"
  status-error-bg: "#FBEAF0"
  status-error-bg-dark: "#412637"
  status-running-bg: "#E8F3ED"
  status-running-bg-dark: "#223830"
  project-lilac: "#BBA9FF"
  project-lilac-ink: "#392678"
  project-blue: "#8FD5FC"
  project-blue-ink: "#143D67"
  project-rose: "#FFACAC"
  project-rose-ink: "#732037"
  project-mint: "#7ADBC9"
  project-mint-ink: "#12433C"
  standalone: "#FFCD8D"
  standalone-ink: "#603409"
  arc-running: "#65E3C0"
  arc-paused: "#FFC47E"
  arc-stopped: "#A6ACDC"
  arc-restarting: "#77CAFF"
  arc-other: "#F3A4DF"
typography:
  page:
    fontFamily: "IBM Plex Sans"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: "40px"
  page-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: "40px"
  body:
    fontFamily: "IBM Plex Sans"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: "20px"
  body-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: "24px"
  label:
    fontFamily: "IBM Plex Sans"
    fontSize: "13px"
    fontWeight: 500
    lineHeight: "20px"
  label-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "13px"
    fontWeight: 500
    lineHeight: "24px"
  engine:
    fontFamily: "IBM Plex Sans"
    fontSize: "20px"
    fontWeight: 600
  project:
    fontFamily: "IBM Plex Sans"
    fontSize: "16px"
    fontWeight: 600
  service:
    fontFamily: "IBM Plex Sans"
    fontSize: "15px"
    fontWeight: 500
  nav-current:
    fontFamily: "IBM Plex Sans"
    fontSize: "14px"
    fontWeight: 600
  state:
    fontFamily: "IBM Plex Sans"
    fontSize: "13px"
    fontWeight: 400
  state-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "13px"
    fontWeight: 400
  health:
    fontFamily: "IBM Plex Sans"
    fontSize: "12px"
    fontWeight: 400
  mono:
    fontFamily: "IBM Plex Mono"
    fontSize: "12px"
    fontWeight: 400
  image:
    fontFamily: "IBM Plex Mono"
    fontSize: "13px"
    fontWeight: 400
rounded:
  r6: "6px"
  r8: "8px"
  state: "10px"
  navigation: "14px"
  field: "14px"
  card: "20px"
  action: "14px"
  legend: "24px"
  panel: "26px"
spacing:
  s4: "4px"
  s8: "8px"
  s12: "12px"
  s16: "16px"
  s24: "24px"
  s32: "32px"
  s36: "36px"
  s40: "40px"
  s48: "48px"
components:
  button-primary:
    backgroundColor: "{colors.accent-default}"
    textColor: "{colors.text-on-accent}"
    rounded: "{rounded.action}"
    height: "{spacing.s40}"
    padding: "0px 16px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-primary-pressed:
    backgroundColor: "{colors.accent-pressed}"
  button-filter:
    textColor: "{colors.text-primary}"
    rounded: "{rounded.field}"
    height: "{spacing.s36}"
  button-remove:
    backgroundColor: "{colors.status-error-bg}"
    textColor: "{colors.status-error}"
    rounded: "{rounded.r6}"
    size: "{spacing.s36}"
  input-search:
    backgroundColor: "{colors.workspace-rail}"
    textColor: "{colors.text-primary}"
    height: "{spacing.s36}"
    rounded: "{rounded.field}"
  nav-current:
    backgroundColor: "{colors.accent-subtle}"
    textColor: "{colors.accent-default}"
    typography: "{typography.nav-current}"
    height: "{spacing.s40}"
    rounded: "{rounded.navigation}"
    padding: "0px 8px"
  nav-current-dark:
    backgroundColor: "{colors.accent-subtle-dark}"
    textColor: "{colors.accent-default-dark}"
    typography: "{typography.nav-current}"
    height: "{spacing.s40}"
    rounded: "{rounded.navigation}"
    padding: "0px 8px"
  project-heading:
    backgroundColor: "{colors.workspace}"
    textColor: "{colors.text-primary}"
    typography: "{typography.project}"
    height: "{spacing.s48}"
    rounded: "{rounded.r8}"
    padding: "0px 12px"
  row-selected:
    backgroundColor: "{colors.accent-subtle}"
    textColor: "{colors.text-primary}"
    height: "{spacing.s48}"
  state-running:
    textColor: "{colors.status-running}"
    typography: "{typography.state}"
  state-running-studio:
    backgroundColor: "{colors.status-running-bg}"
    textColor: "{colors.status-running}"
    typography: "{typography.state}"
    rounded: "{rounded.state}"
    padding: "4px 8px"
  card-lagoon:
    backgroundColor: "{colors.workspace-rail}"
    textColor: "{colors.text-primary}"
    rounded: "{rounded.card}"
    padding: "{spacing.s16}"
  workspace-panel:
    backgroundColor: "{colors.workspace}"
    rounded: "{rounded.panel}"
---

# Marsa desktop preview V3

## Overview

**The project index**

The owner approved Manta as the mark for Marsa (مرسى). The [opt-in V3 review](docs/design/v3/README.md) retains Lagoon, Studio and Tide alongside Harbor. The owner has approved offering a choice of workspaces. Visual approval remains open. The default desktop stays unchanged pending owner approval. V1 remains available at `dd438d16`.

Start with the active engine. Find a Compose project, check its running fraction and warnings, then open the service that needs attention. Search narrows the results while project health still accounts for hidden members.

- One workspace with four independent compositions.
- Independent controls for density and resource view.
- Separate lifecycle and health labels in tables and cards.

### Operational dashboard

The [Overview composition](docs/design/v3/README.md) leads with the selected engine and actionable exceptions. Follow the workspace’s inventory conventions. Harbor stacks lists beside the graphs. Studio gives projects a row of cards. Tide separates the two lists into columns with tinted projects. Lagoon integrates its lifecycle ring and filters into the full-width inventory above the workload panels. Display resource counts by default. Use a single surface treatment for usage and adjacent lists, including their padding and corners. Let the space between panels separate them. Keep CPU and memory together at the logical end, with the newest point at the chronological end in both languages. Use the shared 40 px square command target for icon actions, including the header, disclosures, list commands and editor. Preserve labels for values and status filters. Keep recent activity and disk review available through the sliders button. Reveal engine details, secondary inventory and longer rankings on demand. The scroll track belongs in the logical end inset, outside the aligned data and actions. Give a warning space only when an observation justifies one. Use the shared inspector for visibility, order, width and density. Separate host capacity, runtime allocation and sampled workload consumption.

## Colors

The [Manta palette](docs/reference/brand.md) fixes Coral, Apricot and Ink in the artwork. The [native palette](crates/marsa-ui/src/tokens/color.rs) resolves the saved accent, defaulting to Marsa Coral. Examples use light mode and Comfortable spacing. The `-dark` keys supply dark variants.

**The accent rule.** Changing the accent leaves artwork, project identity, status, destructive actions, charts and ANSI output unchanged.

Use deep coral with white labels in light mode and peach coral with ink labels in dark mode. [Primary controls](crates/marsa-ui/src/tokens/components.rs) and the onboarding sample resolve the same semantic accent and foreground. Hover, press and focus use their own stops. Active routes use an accent tint behind a semibold label and icon. Preserve the user’s chosen accent across layouts.

[Native backgrounds](crates/marsa-gui/src/desktop/appearance.rs) use the first stop for Tint, the second for Solid and both for Gradient. The first stop mixes in 8% of the custom background. Without one, it uses the same proportion of any non-default accent. Soften mixes that stop 60% toward the second. Reverse swaps their order. Lagoon and Studio use 164°. Tide uses 106° with two static curves. Harbor uses a quiet 138° diagonal.

## Typography

[IBM Plex Sans and Sans Arabic](crates/marsa-ui/src/tokens/typography.rs) are the defaults. The page title uses semibold 28 px on a 40 px line in both languages. Arabic gets extra line height for body text and counts. Engine, project and service names step down to 20, 16 and 15 px. Lifecycle uses 13 px and health uses 12 px in both languages.

Use IBM Plex Mono for image tags (13 px in columns, 12 px on cards and stacked rows), short IDs and ports (12 px). Keep Arabic glyph fallback, isolate technical text and preserve punctuation in CLI order.

## Layout

The `design-preview` feature enables the proposals. The [shared shell](crates/marsa-gui/src/desktop/mod.rs) owns navigation, commands and Appearance. The [page header](crates/marsa-gui/src/screens/workspace.rs) holds the title, matching count and actions in 48 px. Selection replaces New container with bulk actions in the same space.

| Proposal | Navigation | Containers |
|---|---|---|
| Lagoon | Brand above the icon rail beside an inset sheet | A running fraction or percentage sits inside a lifecycle ring. Use the legend below it to filter the inventory. |
| Studio | Brand and routes share a theme-aware sidebar | Lifecycle tabs show counts and underline the active filter. Wide tables use tinted state labels. |
| Tide | Horizontal navigation above the shared command row | Project colours extend across headings and cards. Comfortable project headings add up to eight segments beside the running fraction. |
| Harbor | Brand above the labeled sidebar beside an inset sheet | State tabs and project meters share the first viewport. A summary is optional. |

Switching shells preserves the view and [density](crates/marsa-ui/src/tokens/workspace.rs). Lagoon starts with icons, the other styles with labels where space allows. Table supports stacked images and optional grouping. Cards use uniform grid rows. Stop uses a filled square on a round surface. Selection uses a checkbox. Compare shells with the same inventory, view, density, language, appearance and display scale.

| Density | Table row | Card grid row | Page inset | Expanded sidebar |
|---|---:|---:|---:|---:|
| Comfortable | 48 px | 184 px | 24 px | 232 px |
| Compact | 36 px | 160 px | 16 px | 208 px |

### Fit

Use window width for navigation. Vertical layouts collapse to an 82 px rail below 1090 px. Tide uses icons below 1340 px or at any non-default text size. Appearance docks at 1350 px. Its workspace thumbnail, Colors and Layout selectors and action row remain visible while the selected section scrolls. Colors holds theme, accent presets, custom fields and background treatment. Layout holds language, navigation, density and table columns. Subtract the docked panel (360 px) and gap (8 px) from window width to get the available inventory width.

Use [the shared sizing rules](crates/marsa-gui/src/screens/containers/list.rs) for fit. Tables stack image references below 1210 px. Large text, measurements and explicit choices can trigger stacking earlier. Stacked rows reserve at least 48 px. Cards use two columns below 1250 px and up to four at 1700 px. Measurements add 40 px and large text adds 32 px per grid row. Comfortable cards use a 168 px base below 640 px window height.

Tabs require 1160 px. The optional summary requires 1320 px with icons or 1580 px with labels, 720 px height, rows present, standard text, no ID column and an undocked editor. Filters remain available when quick controls yield space.

## Elevation & Depth

Keep inventory surfaces opaque. Fine rules separate rows. Lagoon and Harbor cards use the pale or dark rail fill. Tide cards use a project tint. Studio cards use a small shadow in light mode and a thin outline in dark mode. Appearance casts a larger shadow only when it overlays the page.

## Shapes

All four workspaces share the same inset sheet. Choose Subtle (14 px), Balanced (26 px, default) or Soft (36 px) in Appearance → Layout. The [page radius](crates/marsa-ui/src/tokens/workspace.rs) follows the user across layouts and scales down in previews. Cards use 20 px, inputs and actions use 14 px, the Appearance panel uses 22 px, navigation and popup menus use 14 px and group headings use 8 px. The lifecycle dot is circular (7 px). Project tiles round each corner by 32% of the tile size.

## Components

- **Window toolbar** starts search 8 px inside the leading edge of the page. At the other end, put workspace style, Appearance and Notifications in that order. Give each icon a 40 px square target, localized tooltip and accessible name. Keep the current style in its tooltip. Mark only new warnings on the bell. Keep native window controls at the leading edge, on the right in Arabic. Mirror reading order, directional arrows and the sidebar glyph.
- **[Controls](crates/marsa-gui/src/screens/workspace/controls.rs)** use 40 px window and footer actions, 36 px fields and tools, and a shared 14 px corner radius. [Theme choices, swatches, corners and density](crates/marsa-gui/src/desktop/appearance/choices.rs) have the same sizing, selected state and keyboard behavior during onboarding and in Appearance.
- **Action icons** sit beside the verb on common commands such as Back, Apply, Save, Copy, Download and Remove. Reuse the same glyph for each action in dialogs and settings. Skip and simple value choices can stand alone. Preserve the label and accessible name. A round green check identifies the active workspace in both pickers.
- **[Navigation](crates/marsa-gui/src/desktop/sidebar.rs)** pins Environments and the toggle after the scrollable routes, at the bottom of a vertical sidebar or the end of horizontal navigation. Use a 40 px rounded row with labels and a 40 px circular target for icons. Preserve the saved choice when the window forces icons. Expanded navigation places the 52 × 44 px ray beside the supplied 84 × 44 px [outlined name](assets/brand/status/README.md#desktop) for the language and appearance. Icon mode uses the 44 px ray. The logo has no hover, menu, chevron or status line. Use the supplied color ray for a ready or idle local engine and the grey ray for other states. Always keep the name still. Put connection details and status in the environment control’s tooltip and accessible name. Preserve third-party artwork. Share the environment mark across navigation, Overview, Notifications and environment management. In the menu, give each 32 px mark a name, connection state and room for the same green selection check as the style picker. Keep Manage environments in its own row.
- **Motion** keeps search aligned with the rail while its width changes. Use a critically damped spring for reversible resizing and a 180 ms reveal for panels and style samples. At app launch, allow the [desktop WebP](crates/marsa-ui/src/components/manta.rs) one cycle of at most 3.4 seconds in an active window with a running local engine. Return to the still artwork. Skip playback with Reduce Motion and never restart it on focus, layout or engine changes.
- **Search and actions** separate global commands (Command-K) from container search (Command-F). Search and filters are 36 px high. The primary action is 40 px high.
- **[Project identity](crates/marsa-gui/src/screens/containers/list/reference.rs)** uses the project name to select one of four tile and glyph pairs. Standalone containers have a fifth pair. Tide blends the tile into the workspace at 23% in light mode and 16% in dark mode. Keep the name visible because colours repeat.
- **[Lifecycle](crates/marsa-gui/src/screens/containers/list/lifecycle.rs)** counts each container once across five states. Unhealthy is a separate filter that can overlap Running. Count labels accompany ring colours and tabs.
- **[Rows and cards](crates/marsa-gui/src/screens/containers/list.rs)** render only the requested range. Shift extends selection across visible local rows. Report hidden selections and disable lifecycle actions while a command is pending. Keep the primary lifecycle action visible and offer logs, terminal, inspect and full ID copy in the menu.
- **[Appearance](crates/marsa-gui/src/desktop/appearance.rs)** opens with Command-Option-A and previews changes live. Invalid colours disable Apply. Cancel or Escape restores prior settings. The [interactive review](tests/bench/README.md#desktop-design-review) saves a separate V3 profile. Command-Option-S opens the native style selector. It shares its draft, previews and confirmation flow with onboarding.

## Do's and Don'ts

- Do use the supplied Manta image and preserve each provider’s mark.
- Do check keyboard focus and both densities in English and Arabic, light and dark.
- Do mirror navigation and align actions to logical start and end edges.
- Do keep backgrounds native and static. Reserve images for meaningful artwork.
- Don’t mirror logos, playback controls or technical values.
- Don’t target a command by a tile colour, name or short ID. Verify the endpoint and full ID and confirm removal.
- Don’t migrate other screens before owner approval.
