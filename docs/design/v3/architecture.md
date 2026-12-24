# One shell, four workspace compositions

[D-045](../../15-decisions.md#d-045-retain-multiple-workspace-styles-in-the-isolated-preview) records the choice to support multiple styles in the isolated preview. The default build keeps its existing routes and presentation. The [owner review](README.md) separates approval of a product direction from permission to ship.

## Where the V2 branches went

The inventory below is against [e0bf3bd8](https://github.com/nasraldin/marsa/tree/e0bf3bd89b48fd6eca7ac841589d2ae093461d08). Line numbers refer to that checkpoint. Reproduce the search with `git grep -nE 'WorkspaceDesign|\.design\b' e0bf3bd8 -- crates/marsa-gui/src crates/marsa-ui/src`. Also inspect the palette match, which imports unqualified variants.

| V2 site | Responsibility and fault line | V3 owner |
|---|---|---|
| desktop/appearance.rs 48, 77 | Composition chose gradient angle and wave by Tide identity | Layout angle and wave capability, rendered by the common native background |
| Same 378–380, 387, 521 | Hard-coded picker entries, forced Lagoon collapse on selection, horizontal navigation copy | Descriptor discovery, localized selector, remembered label preference and capability-aware copy |
| desktop/mod.rs 573, 744 | Studio full-bleed and Tide horizontal placement | The shared sheet owns page corners. The descriptor places navigation. |
| desktop/sidebar.rs 37–38 | Studio and Tide each implied command placement, colors and available space | Header, Sidebar or Integrated navigation, horizontal flag and fit policy |
| screens/containers/list.rs 387, 398, 637 | Lagoon legend, Studio tabs and Tide toolbar | Resolved summary, tabs and dense header flags with common fit logic |
| Same 1163, 1227 | Tide group background and segment meter | Independent project tint and project meter flags |
| Same 1541, 1543, 1548 | Studio and Tide card surfaces and elevation | Raised cards or project tint in page policy |
| list/reference.rs 69 | Studio state chip | Status chip policy |
| marsa-ui tokens/color.rs 356, 360 and following match | Theme-specific artwork and shell wash | Remains semantic palette code. Studio gets a lighter pair, Harbor gets its own pair. Named keys have a safe palette. |
| Core preference types, UI re-export, imports, palette tests, appearance test 642 and desktop/review.rs | Schema identity, discovery, fixture selection and assertions | Legitimate boundaries for concrete IDs. The fixture parser never drives an engine decision. |

V2 already shared the Docker client, AppState, route, commands, dialog targets and selection. No design-specific authorization or inventory policy was found. The engineering problem was coupling a growing set of visual choices to unrelated resource rendering paths. V3 has **zero concrete style names in Containers**. The typed [registry](../../../crates/marsa-gui/src/screens/workspace/layouts.rs) is deliberately small enough to read together. Each constant defines the differences from the common constructor. No executable plug-in, per-style controller or parallel window is necessary.

## Ownership and lifetime

```mermaid
flowchart TD
  Profile["Isolated preview profile"] --> Draft["Desktop options and reversible draft"]
  Registry["Compiled layouts and capabilities"] --> Resolve["Resolve active layout and page policy"]
  Draft --> Resolve
  Resolve --> Shell["Desktop window, navigation and overlays"]
  Tokens["marsa-ui palette, direction, type and controls"] --> Shell
  Shell --> Route["Current route and semantic page regions"]
  Route --> Resources["One ContainerView"]
  Services["Shared AppState and environment snapshots"] --> Resources
  Resources --> Projection["Ordered IDs, selection summary and project health"]
  Projection --> Choice{"Active presentation"}
  Choice --> Table["Virtual Table"]
  Choice --> Grid["Virtual Cards"]
  Table --> Actions["Shared commands and confirmation"]
  Grid --> Actions
```

- [Desktop](../../../crates/marsa-gui/src/desktop/mod.rs) retains the window, active route and environment, children, shared services, global search, focus, dialog and toast owners. A page contributes identity, count, search, actions, body and optional details. [Navigation](../../../crates/marsa-gui/src/desktop/sidebar.rs) anchors the search field to the page, keeps the Manta image separate from interaction, and pins the environment picker and toggle after the scrolling route list. The rail and search offset use the same GPUI spring. Tide puts the routes above the command row so the native buttons stay clear. New VM management would enter as another route, with no new shell. It is outside this work.
- [Local engine artwork](../../../crates/marsa-ui/src/components/manta.rs) keeps the name fixed and changes the ray at logical start. The [launch budget](../../../crates/marsa-gui/src/desktop/status.rs) belongs to the first desktop in a GPUI application. A visible, active launch with the local engine ready or idle can play one cycle. Subsequent status changes and window activations use the still assets. The pinned [GPUI image element](../../../third-party/gpui/gpui-pre-0.3.16/src/elements/img.rs) requests a draw every display frame for an animated image. The preview reuses that decoder with a single [stepped GPUI animation](../../../third-party/gpui/gpui-pre-0.3.16/src/elements/animation.rs) at the WebP frame interval. The [export checks](../../../xtask/docs-check/brand.test.mjs) verify the 40 equal frame delays. No second clock drives playback.
- [Workspace](../../../crates/marsa-gui/src/screens/workspace.rs) resolves the page policy on preference changes. The existing GPUI app globals carry that policy, density and columns for this single-window preview. Simultaneous independently themed windows would need window-scoped state. Policy is copied once for a draw. Rows do not search the registry.
- The shell renders only the selected workspace. [The selector](../../../crates/marsa-gui/src/desktop/appearance/selector.rs) temporarily replaces its visible content with four small schematics and one example built from local primitives. The [sample and thumbnails](../../../crates/marsa-gui/src/desktop/appearance/preview.rs) read the draft for each layout. They resolve navigation and inventory sections against the window that will remain after Apply, with the editor dismissed. The [fit rules](../../../crates/marsa-gui/src/screens/workspace/layouts.rs) also drive the live table. No preview establishes another session. Its two color input subscriptions are owned by the editor and end when the editor closes. The selector uses the static logo. Backgrounds and project meters are static. [Resource ownership](resources.md) covers the one projection, virtual grid, range selection, pending action and invalidation paths.
- The [inspector](../../../crates/marsa-gui/src/desktop/appearance/inspector.rs) and selector share [theme, preset, corner and density choices](../../../crates/marsa-gui/src/desktop/appearance/choices.rs). [Control geometry](../../../crates/marsa-gui/src/screens/workspace/controls.rs) is common to buttons, fields, and filters. Appearance docks at 1350 logical pixels and overlays at smaller sizes. The overlay intercepts input and has its own separator. Optional summary, label fit, tabs and control placement are independent. All layouts use the same inset and [corner geometry](../../../crates/marsa-ui/src/tokens/workspace.rs). Keep a shared rule shared until a measured distinction warrants another capability.

## Preferences and migration

The [bounded profile](../../../crates/marsa-core/src/settings/workspace.rs) stores stable textual IDs and eight optional named overrides. Array position carries no identity. A round-trip test fills every slot with 24-byte names, both custom RGB values and booleans under 4096 bytes. Larger input is rejected before parsing. No endpoint, query, selection, credential or engine configuration is serialized.

1. Start with application defaults and the selected layout's recommendations. A fresh evaluation starts in Harbor, with grouped Table and comfortable spacing. Lagoon recommends icons and its summary. Explicit launch arguments choose the initial style, locale and theme. With no style argument the saved profile wins.
2. Resolve global theme, language, accent or custom color, fill, gradient options, page corners and density. The optional `corners` field accepts `subtle`, `balanced` or `soft`. Older profiles default to `balanced`. System appearance follows the native window. Apply the active key's label and summary choices, and the common Containers mode, order, grouping and column settings. Resource options do not travel inside a layout.
3. Apply reversible editor choices. Use effective capabilities and available width, height and text size for final fit. Hiding a label, column or summary does not overwrite the preference. Native accessibility behavior takes precedence where supported. No additional animated transition is required.
4. Apply writes in a background task using a new file beside the destination, sync and atomic rename. The newest submitted edit wins over older delayed writes. Failure leaves the draft open with an error. Escape restores the snapshot and previous focus when available. Separate resets cover current workspace, colors, resource view and all appearance preferences. Reset all preserves language. Selection and filters are session state.
5. Interactive review uses `target/qualification/appearance-v3.json`. If absent, read V2 without overwriting it. Versions 0, 1 or missing migrate to 3. The shipped V2 writer omitted resource mode. Explicit legacy List becomes flat stacked Table. Project Tree becomes grouped Table. Cards remains Cards. Unsupported versions including 2 and malformed JSON are not interpreted. For recognizable versions, salvage valid top-level fields if one section fails. An invalid resource section loses that section's settings. Unrecognized keys cannot enter the record.
6. On an unavailable ID use a registered replacement or fall back to Harbor, then first available. A rename transfers explicit overrides unless the destination already has its own. Recovery shows a localized notice. A normal open does not rewrite a damaged file. Before an explicit save over invalid bounded data, preserve the previous bytes in a sibling recovery file. Oversized files and non-regular files require separate repair. At capacity a previously unrecognized named slot can be reclaimed. Increase the bound deliberately before adding enough layouts to exhaust it.

## Live changes and safety

```mermaid
stateDiagram-v2
  Active --> Choice: Open style picker or preview onboarding
  Active --> Editing: Open Appearance
  Editing --> Choice: Change style with a valid draft
  Choice --> Editing: Back to Appearance
  Choice --> Choice: Select or personalize
  Choice --> Saving: Apply or Continue
  Editing --> Saving: Apply
  Choice --> Active: Cancel or skip
  Editing --> Active: Cancel
  Saving --> Active: Save succeeds and restore focus
  Saving --> Editing: Retry after write failure
```

The selector updates the draft over the existing child entities. The semantic state survives even while a different body is displayed. Table and Cards map the current visual position through [the shared viewport](../../../crates/marsa-gui/src/screens/containers/list/grid.rs). A changed filter, removed row or fresh inventory can alter the best available anchor. No independent style stores a duplicate selection.

| Situation | Behavior |
|---|---|
| Confirmation, create dialog, command palette or production onboarding owns input | Refuse to open a second selector. Preserve targets and input. Native tests open Create and Remove and verify the dialog still owns the window. |
| Valid pending settings | Enter the picker in the same draft. Previous style previews the original. Cancel restores exact starting choices. Invalid hex prevents confirmation. Saving blocks duplicate edits. |
| Active operation, monitor, detail or background task | Retain existing entity and service owner. Switching itself issues no operational command. Pending targets and eligibility continue to be checked by the resource owner. |
| Connection failure or update while changing style | Keep the current endpoint and error state. Normal snapshot publication still governs invalidation. A deliberate environment change continues to retire environment-specific state. |
| Live logs, terminal or engine lifecycle | Ownership is unchanged by inspection. The isolated harness cannot certify real stream continuity or reconnect behavior. Qualify these on a dedicated runner before rollout. |

## Maintenance guide

1. **Add a fifth style.** Start beside the four constants in `screens/workspace/layouts.rs`. Choose a stable key, add English and Arabic name and description keys, and register the descriptor in `ALL`. Use an existing wash or add a token pair and contrast cases. For a permanent enum variant update the core spelling, reserved names, palette match, review CLI and gallery matrix. For a named key use validated construction as in `fixture()`. Check shortcut and viewport capacity, including the smallest selector. The qualification-only sample composes Tide with tabs and a chip, suppresses the wave, renders in all four variants and switches away. It is absent from the picker and launch script.
2. **Change Lagoon only.** Edit `LAGOON`, its text, or its wash. Check the summary-enabled and hidden paths. Compare the other three using identical data. The previous approach required checking every conditional in the audit table.
3. **Change a shared component.** Start in marsa-ui for tokens and primitive behavior. Keep lifecycle commands with Containers. Run contrast and component tests, then inspect every affected style and direction.
4. **Retire a layout.** Remove its discovery and entry points, keep decoding its old key and verify fallback, notice, other overrides and profile recovery. Keep at least one built-in available.
5. **Replace one.** Register the destination first. Pass an explicit old/new pair to `restore` at the profile boundary. Test with and without existing destination overrides. Do not reuse a retired ID for different meaning.
6. **Migrate saved choices.** Extend version handling and validate bounded legacy, missing, corrupt and newer inputs. Preserve unknown files. Confirm a separate launch loads the intended state and cancel leaves bytes unchanged.
7. **Add a resource page.** Add one semantic route, page header and body. Own the snapshot, permissions, context, detail and updates once. Supply actions and optional summary through shared components. Consume effective policy.
8. **Add a view.** Demonstrate a distinct task and information model in the decision matrix. Reuse projected IDs, target checks, summary, menus and viewport anchoring. Add explicit migration and measure 50,000 resources.
9. **Test a single layout.** Run `cargo test --locked -p marsa-gui --features qualification,design-preview --lib workspace::layouts`. Open `./tests/bench/review.sh interactive ar-dark lagoon`. Check the relevant policy, then sample the minimum width and a scaled font.
10. **Check all layouts.** Run `./tests/bench/review.sh gallery`, inspect both resource modes and use the [release harness](../../../tests/bench/README.md#desktop-design-review). Run `python3 tests/bench/relaunch.py /path/to/native_desktop --tour` on a graphical Mac. The extra test exercises the real startup order omitted by hidden snapshots.

## Operational Overview

The [Overview controller](../../../crates/marsa-gui/src/desktop/overview.rs) owns the selected target, sample plan and task lifetimes. All layouts consume the same snapshot. Layout policy decides chrome, emphasis, column fit and project meters. A target change invalidates prior observations. The external client projects the same listing into inventory and project health off the UI thread. Visible managed Overview can hold one [VM capacity stream](hardening/engine-lifecycle.md) when statistics are enabled. The Machine page reads disk usage separately. Providers supply optional capabilities independently.

One bounded history serves both charts and ranked rows. It stores at most 31 timestamps and at most 48 sampled container identities per reading. The two-second delay follows each completed stats request. Ranking and charts disclose incomplete CPU and memory coverage independently. The first 48 running identities in listing order are candidates, without rotation. External inventory refreshes after at least 15 seconds. An incomplete response keeps the last known counts with a warning. Missing measurements stay empty. Two consecutive reads without any inventory trigger rediscovery.

The [activity reader](../../../crates/marsa-gui/src/desktop/environment_health.rs) shares a bounded request across the bell, the optional five-row Overview summary and opt-in system health alerts. The [notification panel](../../../crates/marsa-gui/src/desktop/notifications.rs) displays the selected engine’s retained events with a virtual list. The client caps history at 256 events, strips command arguments and limits field lengths. The one-hour warning check runs every 60 seconds while the preview is visible and monitoring is enabled. The dedicated Activity page already refreshes its own list. Opening the bell reads the configured 1, 6 or 24 hours, with a 15-second refresh during monitoring. The Overview summary stays within one hour. An environment change drops the previous list, cursor and task. A response must match the current endpoint or local engine generation and observation plan.

Turning off activity collection suppresses all these reads. When live monitoring is off, opening the bell requests one read. Only explicitly enabled macOS health alerts can keep the reader running in the background. No notification action starts an engine. The badge tracks new unhealthy transitions, out-of-memory events and explicit failures. A normal exit alone does not imply a failure.

Storage refresh is independent of event history. Widgets own no timers. Hiding Overview or its window releases the observation tasks. Hiding both usage and top consumers skips container stats. Hiding disk accounting releases its reader. Hiding Recent activity only changes presentation. While monitoring and collection are enabled, Attention still consumes the [shared event projection](hardening/architecture.md). Disabling Overview monitoring keeps the last available inventory and permits manual inventory refresh.

Each [workspace descriptor](../../../crates/marsa-gui/src/screens/workspace/layouts.rs) chooses an Overview composition through its page policy. The [shared layout code](../../../crates/marsa-gui/src/desktop/overview/dashboard.rs) groups adjacent, visible sections only when their widths are flexible. The default inventory width now follows the workspace. Explicit full-width overrides still occupy a row. The two-column threshold is 760 logical pixels of usable content or 940 with larger text. At the default text size, 1120 pixels allow Tide to separate projects from top containers in a third column. Lagoon reserves a full row above those panels for its summary at 760 pixels and above. The inline ring uses the same paths as the container inventory with colours matched to the current surface. Studio moves projects into a wrapping row beneath the ranking and usage panels. Harbor keeps both lists beside stacked usage graphs. The inventory ring uses disjoint lifecycle counts, excluding overlapping health states.

The [inventory](../../../crates/marsa-gui/src/desktop/overview/dashboard/inventory.rs) derives its filters from counts alone. Alerts provide direct access to unhealthy and restarting containers. The lifecycle ring also lists restarts in its legend. The resource shortcuts start expanded. Collapsing them hides the optional ring and keeps container counts and filters available. Zero remains meaningful for the total and resource destinations. An unavailable count is displayed as a dash.

The dashboard applies one panel background, corner radius and inset to usage and neighbouring lists. Studio uses the same raised treatment for panels and individual project cards. The ranking shows both metrics at 400 logical pixels of available content and the default text size. Narrower columns keep the selected metric. The runtime capacity line uses the selected engine’s reported capacity or its configuration. Only a managed environment can use managed VM measurements. Host capacity stays in the expandable details.

The [shared icon command](../../../crates/marsa-gui/src/screens/workspace/controls.rs) sets the target and corner size and supplies the tooltip and accessible name. Normal buttons retain their keyboard activation and disabled behaviour. The gallery verifies all four edges of the three header commands in each of the 16 default variants.

The [chart renderer](../../../crates/marsa-gui/src/desktop/overview/usage_history.rs) uses elapsed time since each reading to place it within the selected range. The latest reading has a visible endpoint even before another sample arrives. Each gap closes its own fill. Neighbouring timestamps determine the hover boundary in the same technical coordinate system.

The version 3 profile validates the widget order, widths, visibility and chart window. Up to twelve pins use display fingerprints scoped by environment and resource type. Commands resolve actual targets through the current inventory. Recently opened container identities remain in memory. No endpoint path or resource name is serialized into the display profile.

The [desktop scroll wrapper](../../../crates/marsa-gui/src/desktop/mod.rs) lets GPUI render its native track in the existing logical end inset. Header and body retain the same content bounds. Overview, the inspector and vertical navigation have separate scroll identities. The [gallery](../../../crates/marsa-gui/src/desktop/review.rs) samples the track in both directions at 960 and 1440 logical pixels. The page bases column fit on the effective rail, density and docked inspector. An overlay inspector leaves the underlying width unchanged.
