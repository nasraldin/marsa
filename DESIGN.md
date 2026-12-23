---
name: "Marsa desktop preview"
description: "Opt-in native shell and Containers proposal pending owner approval."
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
  workspace: "#FFFFFF"
  workspace-dark: "#141C2A"
  workspace-rail: "#F3F6FB"
  workspace-rail-dark: "#1E293C"
  workspace-rule: "#E9EDF3"
  workspace-rule-dark: "#2A3549"
  bg-sidebar: "#EDF3FC"
  bg-sidebar-dark: "#192337"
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
typography:
  section:
    fontFamily: "IBM Plex Sans"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "28px"
  section-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "32px"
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
  mono:
    fontFamily: "IBM Plex Mono"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: "20px"
  project:
    fontFamily: "IBM Plex Sans"
    fontSize: "14px"
    fontWeight: 600
  service:
    fontFamily: "IBM Plex Sans"
    fontSize: "14px"
    fontWeight: 500
  state:
    fontFamily: "IBM Plex Sans"
    fontSize: "12px"
    fontWeight: 400
  state-ar:
    fontFamily: "IBM Plex Sans Arabic"
    fontSize: "13px"
    fontWeight: 400
rounded:
  r6: "6px"
  r8: "8px"
  navigation: "10px"
  panel: "18px"
spacing:
  s4: "4px"
  s8: "8px"
  s12: "12px"
  s16: "16px"
  s24: "24px"
  s32: "32px"
  s36: "36px"
  s48: "48px"
components:
  button-primary:
    backgroundColor: "{colors.accent-default}"
    textColor: "{colors.text-on-accent}"
    rounded: "{rounded.r6}"
    height: "{spacing.s36}"
    padding: "0px 10px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-primary-pressed:
    backgroundColor: "{colors.accent-pressed}"
  button-filter:
    backgroundColor: "{colors.bg-canvas}"
    textColor: "{colors.text-primary}"
    rounded: "{rounded.r6}"
    height: "{spacing.s36}"
    padding: "0px 8px"
  button-remove:
    backgroundColor: "{colors.status-error-bg}"
    textColor: "{colors.status-error}"
    rounded: "{rounded.r6}"
    size: "{spacing.s36}"
  input-search:
    backgroundColor: "{colors.bg-canvas}"
    textColor: "{colors.text-primary}"
    height: "{spacing.s36}"
    rounded: "{rounded.r6}"
  nav-current:
    backgroundColor: "{colors.workspace}"
    textColor: "{colors.accent-default}"
    height: "{spacing.s36}"
    rounded: "{rounded.navigation}"
    padding: "0px 8px"
  project-heading:
    backgroundColor: "{colors.workspace-rail}"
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
  workspace-panel:
    backgroundColor: "{colors.workspace}"
    rounded: "{rounded.panel}"
---

# Marsa desktop preview

## Overview

**The project index**

The owner approved Manta as the Marsa mark. The native shell and Containers layout remain an isolated, opt-in preview. Rollout requires separate owner approval.

The selected engine sits above navigation. Each project heading shows how many containers are running and flags unhealthy members, even when a search hides them. The table keeps names, image tags and actions aligned across projects.

- One continuous work surface with a tinted sidebar.
- Separate labels for lifecycle and health.
- Mirrored navigation with stable technical text.

## Colors

The [Manta palette](docs/reference/brand.md) fixes Coral, Apricot and Ink in the artwork. Controls use the saved accent. The default Marsa Coral appears deep red in light mode and peach in dark mode. For Coral, `AccentFocus` matches the primary action colour.

Component examples use light mode at default density. The `-dark` keys supply dark colours. GPUI resolves [native colour roles](crates/marsa-ui/src/tokens/color.rs) at runtime. The default sidebar gradient runs from `AccentSubtle` to `BgSidebar` at 164° and reaches the neutral shade at 64%. `WorkspaceRail` fills project headings.

**The accent rule.** Changing the accent leaves artwork, status, destructive actions, charts and ANSI output unchanged.

## Typography

[IBM Plex Sans and Sans Arabic](crates/marsa-ui/src/tokens/typography.rs) share a semibold page heading and give Arabic extra line height. Project names are semibold and container names medium. State labels use 12 px in English and 13 px in Arabic. Keep image references, port mappings and IDs in IBM Plex Mono with Arabic fallback. Isolate technical strings so their digits and punctuation stay in CLI order.

## Layout

The [shell](crates/marsa-gui/src/desktop/mod.rs) uses logical start and end edges. Align the title, toolbar and table to one inset. The title row holds its height (48 px) when selection replaces the creation button with bulk actions.

| [Density](crates/marsa-ui/src/tokens/workspace.rs) | Row and group height | Page inset | Sidebar |
|---|---:|---:|---:|
| Comfortable (default) | 48 px | 24 px | 232 px |
| Compact | 36 px | 16 px | 208 px |

The collapsed sidebar is 88 px wide. Appearance docks at a window width of 1350 px. Subtract 368 px for the docked panel and gap before checking available width.

| Available width | Table behaviour |
|---|---|
| Below 1120 px | Hide age. Search narrows from 304 to 190 px whenever age is hidden. |
| Below 1190 px | Show the project filter icon alone until a project is selected. |
| Below 1200 px | Reduce the state column from 212 to 152 px. In Comfortable, stack health below state. |
| From 1360 px | Allow the optional short ID unless the text size is Large or Extra Large. |

## Elevation & Depth

A flat workspace contains the inventory. Fine rules separate adjacent rows. The 360 px [Appearance panel](crates/marsa-gui/src/desktop/appearance.rs) casts a shadow when it overlays the workspace. When docked, it sits beside the page with an 8 px gap.

## Shapes

Use a small radius for fields and buttons (6 px), a wider curve for project bands (8 px) and navigation (10 px), and rounded outer panels (18 px). The state dot is circular (7 px).

## Components

- **[Navigation](crates/marsa-gui/src/desktop/sidebar.rs)** shows the local mark at 38 px through `img(marsa_ui::MARSA_MARK)`. The active route uses the accent for its label and icon on the workspace fill. Collapsed controls keep tooltips and accessible names.
- **Search and filters** share a 36 px height. Command-F focuses search. Command-K opens commands. Command-B toggles the sidebar.
- **[Project headings](crates/marsa-gui/src/screens/containers/list/reference.rs)** pair the running fraction with up to eight meter segments in Comfortable. Compact retains the fraction. An alert icon and count identify unhealthy members.
- **[Table rows](crates/marsa-gui/src/screens/containers/list.rs)** keep a fixed height for viewport rendering. Use a labelled state dot and a separate health label. Tint selected rows and show the hidden selection count when filtering. Keep removal in its own error colour.
- **Appearance** opens with Command-Option-A. Changes preview live. Cancel restores the previous settings. Invalid colour values disable Apply.

## Do's and Don'ts

- Do use the supplied Manta image and preserve each provider’s mark.
- Do check keyboard focus and both densities in English and Arabic, light and dark.
- Don’t mirror logos, playback controls or technical values.
- Don’t target a command by a shortened ID or skip removal confirmation.
