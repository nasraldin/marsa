# M6-17 · Marsa desktop design review

**Proposed. Owner decision pending.** [D-041](../15-decisions.md#d-041-adopt-the-manta-identity) approves Manta. [D-044](../15-decisions.md#d-044-review-the-desktop-in-isolation) proposes this shell. The shipped interface remains the default. This branch stacks on #168 at `acd017d2`, which already contains main at `e09c37ef`.

[Full audit](audit.md) · [Dialog and menu ledger](overlays.md) · [Design tokens and components](../../DESIGN.md) · [Measurements](performance.md) · [Reproduction](../../tests/bench/README.md#desktop-design-review)

## Current owner review

[Compare the four V3 workspaces](v3/README.md). [D-045](../15-decisions.md#d-045-retain-multiple-workspace-styles-in-the-isolated-preview) records the decision to retain multiple styles. Harbor is recommended for evaluation. The production default remains unchanged. [Architecture](v3/architecture.md) · [Container decision matrix](v3/resources.md) · [Current measurements](v3/performance.md)

## V2 checkpoint

[Compare Lagoon, Studio and Tide](v2/README.md) with the same table and cards. [V2 measurements](v2/performance.md) use fresh runs of V1 as control. Studio was recommended at this checkpoint. Start it with `./tests/bench/review.sh interactive ar-light studio`. V2 uses `target/qualification/appearance-v2.json`. The initial studies, captures, profile and geometry below record V1 at `dd438d16`. Its three resource views remain useful as independent choices inside each V2 design.

## What to try in V1

Run `./tests/bench/review.sh interactive en-light` on Apple silicon with the repository build prerequisites. Choose ar-light, ar-dark or en-dark for another starting appearance. The fixture starts in Containers so the first comparison is reproducible. The shipping initial route remains unchanged. Apply stores the preview profile in ignored `target/qualification/appearance.json`. A saved preference takes priority on reopening.

1. Verify the selected engine. Search for `observatory-grafana-1` with ⌘F. Its row is running, but its project still has an unhealthy neighbour. Clear the field, pick the project, open the unhealthy row and return.
2. Open the same menu from the ellipsis or a secondary click. Choose a detail tab. Use ⌘K and Escape to restore focus. Shift-select a range of local rows and filter by state. Check the hidden count and the target list before cancelling removal.
3. Use ⌘B and ⌥⌘A. Try Ocean, compact rows, icon navigation and a container ID column. Type a partial hex value, correct it, switch to Arabic and change appearance. Escape restores the starting state. Reset restores visual defaults while keeping the current language.
4. Compare a 960 × 600 window with 1440 × 900. The inspector overlays the table below 1350 logical pixels. Above that it docks into a separate slot. Long identifiers elide. Copy ID uses the complete value.

The interactive harness has no engine services. Start, pause, restart, stop and confirmed local removal operate on disposable in-memory Containers rows. Reopen to restore the sample. This demonstration does not synchronize those edits to the other routes. Creation opens its native form with submission unavailable. Live logs, terminals, inspections, launches and host operations need separately authorized engine qualification.

## Native evidence

| Existing workspace | Project index |
|---|---|
| ![Original Containers](native/before.jpg) | ![English light](native/main-en-light.jpg) |

| English dark | Arabic dark |
|---|---|
| ![English dark](native/main-en-dark.jpg) | ![Arabic dark](native/main-ar-dark.jpg) |

| Arabic light | Inspector in Arabic dark |
|---|---|
| ![Arabic light](native/main-ar-light.jpg) | ![Appearance](native/appearance.jpg) |

These are scaled review copies. The live window includes system controls. The GPUI render harness captures the app content without window-server chrome. The full-resolution local package contains the four languages and theme combinations for each comparison. No screenshot is used as application wallpaper.

## Alternatives and review history

| A · Calm native | B · Developer workspace | C · Expressive project index |
|---|---|---|
| ![List](native/calm.jpg) | ![Dense table](native/developer.jpg) | ![Grouped index](native/study.jpg) |
| Two-line identity, 56 px pitch, generous margin. Good for a few services. Weak cross-project scan and fewer visible rows | 36 px rows, collapsed rail and IDs. Good for expert scanning. Higher discovery cost and less identity | 48 px rows, labelled rail and project hierarchy. Slightly fewer rows. Recommended because related services and failures stay together |

1. **Composition.** The three studies ran in GPUI. C carried the clearest grouping. The initial strip of mode buttons consumed space, the utility area competed with search and project headings still communicated too little.
2. **Disclosure.** The [second build](native/second.jpg) condensed choices, aligned search and updated inspector controls. Comparing a narrow Arabic overlay with a docked English panel exposed width pressure. A partial custom colour still showed the normal hint.
3. **Status and validation.** The [third build](native/third.jpg) separated health from lifecycle, added project summaries, project filtering, row context actions and immediate validation. Render inspection caught deferred popup timing and two weak cues in the inspector. A filter could hide an unhealthy project member from the summary.
4. **Verification.** A [single result](native/matching.jpg) now retains the complete endpoint-local project counts. The picker indexes projects before filtering, independent of table mode. A checkmark and labelled sidebar checkbox supplement selected fill. Two columns keep preset rows balanced. The independent finish reviewer scored these three corrections resolved. The owner retains the design decision.

## Ownership and composition

```mermaid
flowchart TD
  Host[Native window and title controls] --> Root[GPUI Root and Desktop]
  Root --> Nav[Engine and route rail]
  Nav --> Router[Route and command palette]
  Router --> Page[Page header and action slot]
  Page --> Tools[Local search and filters]
  Tools --> Body[Virtual list or detail]
  Root --> Layers[Inspector, toast and modal layers]
  Store[Typed endpoint snapshots] --> Feature[ContainerView]
  Feature --> Cache[One current projection]
  Cache --> Body
  Feature --> Commands[Existing validated service commands]
  UI[Shared marsa-ui tokens and components] --> Root
  UI --> Body
  Router -. after approval .-> Future[Next resource adapter]
```

Desktop owns native chrome, locale, appearance, engine scope, route, global shortcuts, notifications, palette and inspector placement. The shared page header accepts identity, count and a single action slot. Each route contributes local tools and one scrolling body. Containers supplies its own search, mode, sorting, projection, selection anchor and detail state. A detail view replaces the body in the same entity. Leaving a route releases stream work. Re-entry may reconstruct the projection. Endpoint changes invalidate stale targets and project choices. Keep local and external identities separate even when names match.

Use existing controls, accessible labels, focus handles, typed state, standard dialogs and the shared table machinery before adding primitives. The proposal reuses the header in Desktop and Containers, logical geometry in the rail and page, and one row menu builder for overflow and secondary click. Essential actions are search, scope, creation and the eligible lifecycle action. Selection takes the creation slot. Logs, terminal, inspect and copy are contextual. Mode, project and columns sit one level deeper. Deletion stays separated behind the existing review and force acknowledgement. No automated approval path is introduced.

The regular app still uses the existing settings service. The review profile is isolated to the qualification executable. One primary desktop window is assumed. Move global review geometry into per-window state before supporting concurrent layouts.

## Preferences, themes and direction

```mermaid
flowchart LR
  Defaults[Typed defaults] --> Saved[Validated versioned profile]
  Saved --> Edit[Temporary editor values]
  Edit --> Theme[System or explicit appearance]
  Edit --> Locale[System or explicit language]
  Theme --> Palette[Semantic colours and bounded tint]
  Brand[Approved Manta art] --> Rail[Engine rail]
  Palette --> Rail
  Palette --> Controls[Component theme and tokens]
  Locale --> Direction[Logical direction and IBM Plex]
  Direction --> Controls
  Edit --> Fit[Density, rail and column preferences]
  Fit --> Width[Available width and type constraints]
  Width --> Visible[Header and virtual rows]
  Controls --> Visible
  Edit --> Apply[Validate and atomically replace review profile]
  Edit --> Cancel[Restore opening values and focus]
```

Stored defaults are system appearance and language, Coral, comfortable rows, a labelled rail, gradient, ports and age. System appearance follows the window. The fixture seeds English unless started in Arabic. A valid saved profile overrides launch seeds. Edits preview immediately. A temporary width constraint never overwrites the saved column choice. The ID yields below 1360 and at large text sizes, age below 1120. These widths subtract the docked inspector. The profile has one versioned schema, a 4096-byte limit, migration from v0 and rejection of unsupported versions or invalid fields. Invalid files fall back to the launch state. An invalid colour prevents Apply. File errors keep the editor open.

The visual hierarchy runs from the [brand](../reference/brand.md) through semantic palette and density to native component roles. Accent and background accept six hex digits, with optional #. Custom fills are adjusted toward predictable light and dark stops. Rail tint mixes a maximum of 6% custom colour in light and 9% in dark. Gradient uses one native linear fill. Flat tint and solid neutral use constant fills. Content stays opaque. Changing colour leaves status, destructive controls, charts, ANSI colours and provider art independent. No animation loop is added.

## Acceptance and migration order

The qualification gate covers both scripts and themes, current geometry, keyboard return, mixed service health, reversible preferences, large projections and cancellation. Test the minimum, a laptop width and a wide physical screen before adopting any new layout. Record native screenshots and compare release traces. Existing pixel fixtures retain their reviewed baselines. The new JPEGs are review evidence, not automated pixel assertions. Re-run the native gallery and inspect changes before replacing them.

1. Obtain an explicit owner decision on the V2 direction, the two densities, information hierarchy and preference model. Keep the feature off until then.
2. After approval, qualify VoiceOver reading order, focus containment, high contrast, reduced motion, large text, actual high-resolution external displays and a disposable engine. Resolve search, startup CPU and resize costs. Review per-window preferences, production storage, fallback, import/export, shortcuts and reset scope.
3. Migrate details, logs, terminal, files and creation. Then adapt Images, Volumes, Networks and Stacks with shared column order, width, saved filters and per-resource defaults. Retain bounded rendering and authorization for every operation.
4. Adapt Overview, Machine, Disk, Activity, Reports, Settings and setup. Integrate existing log and terminal typography, buffer and stream preferences, navigation ordering and saved layout profiles. Keep independent VM management on the D-042 roadmap.
5. Re-run physical platform and 72-hour qualification before any default switch. Each phase needs its own review and rollback plan.
