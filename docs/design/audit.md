# Desktop audit · M6-17

The reference was the macOS release application at the head of #168 with a capture harness added at `5030d865`. [Before](native/before.jpg) and [proposal](native/main-en-light.jpg) show the same ten synthetic services. Capture names below refer to the local review gallery. Each name expands to en-light, en-dark, ar-light and ar-dark. See [method and limits](performance.md).

This is a heuristic review of the application, its Rust sources and native renders. It has no participant timings, screen reader certification or production telemetry. A rendered shell can show an empty response when a service is absent. A disabled New container in the baseline reflects the disconnected fixture. It would be incorrect to count it as a product defect.

## Coverage

**Rendered** means implemented and exercised with the native fixture. **Source** means implemented but unexercised. **Partial** distinguishes a visible entry point from an untested operation. **Blocked** identifies the missing environment. **Planned** and **Missing** mean no usable route was found. The [overlay ledger](overlays.md) traces the 20 explicit dialog registrations plus menu triggers. The [route enum](../../crates/marsa-gui/src/desktop/navigation.rs) defines the following complete route set. Names retain code spelling for replay.

| Surface and capture | Exercised in the fixture | Remaining coverage |
|---|---|---|
| Window and shell · main, collapsed, palette, setup | Rendered title, traffic lights in the live run, active rail, endpoint, engine, commands and setup entry. Keyboard navigation and return | Source for environment picker, health polling, toast, notifications and completion. Blocked for real context changes, folder grants and host startup. First-run CLI links partial under M6-11 |
| Overview | Rendered overview panels | Source for remote digest comparison, per-engine updates and actionable metrics |
| Containers | Rendered table, list, cards, tree, standalone and Compose groups, sort control, query, filters, scope, collapse, multi-select and confirmation | Partial for create validation and service actions. Source for port launch, system clipboard, external targets and operation replies |
| detail, logs, terminal, files, stats, inspect | Rendered detail tabs, summary and service-free placeholders | Blocked for live streams, shell input, file transfer, environment reveal and inspections requiring an engine. Mounts, networks and ports use the detail model. Secrets stay concealed |
| Images | Rendered native inventory and toolbar | Source for detail, run, layers, pull, push, tags and destructive operations. No dedicated build-history route found |
| Volumes, Networks | Rendered empty resource states and shared actions | Source for create forms, membership, cleanup, path review and volume file management |
| Compose (Stacks) | Rendered entry and grouped inventory | Source for deployment, source selection, options, secrets and lifecycle operations |
| Machine | Rendered managed engine view | Source for resource editor, startup details and approval. Independent VM hosting planned under D-042 |
| Disk | Rendered storage and cleanup entry | Source for cleanup review and maintenance. Blocked for real reclamation |
| Activity, Reports | Rendered event and report pages | Source for live history, external observations and approval review |
| Settings · General, Notifications, Logs | Rendered preferences, language, appearance and stream controls | Partial for persistence outside the review profile. Source for OS notifications |
| Settings · Sharing, Environments, Registries, Agents | Rendered sections | Source for bind grants, external Docker transport, trust, credential storage and agent permissions. The local environment pane is excluded from shared images |
| Settings · GitSources, ConfigSets, ComposeTemplate | Rendered sections | Source for credentials, deploy secrets, edits and template validation |
| Settings · Updates, About | Rendered sections and brand | Source for update checks. No standalone Help route found |
| Shared UI | Rendered indicators, field, dropdown, checkboxes, dividers, icons, focus, callouts and dialogs | Source for split panes, native menus, interactive resize handles and host accessibility bridges |

### Interaction ledger

| Evidence | Status and boundary |
|---|---|
| one, empty, inventory, long, large-text, small-text, minimum, narrow, medium, laptop, desktop | Rendered cardinality, overflow and layout. Widths above the display bounds clamped |
| loading, stopped, stopping, failed, offline, failure, pending | Rendered injected states. Startup and shutdown share loading treatment. Reconnection timing, permission denial, successful remote completion and background progress remain source-only |
| focus, hover, single, multi, all, hidden, mixed | Rendered keyboard focus, hover, partial and full selection, filtered selection and group folding. The named mixed case folds a group |
| filter, search, none, matching, advanced, project | Rendered query, no results, state and project filters. Search preserves project health even with one visible match |
| menu, context, confirm, create, invalid, appearance, narrow-editor | Rendered secondary actions, force warning, disabled submission, input error and reversible appearance. Esc dismissed creation and removal. No live destruction |
| ocean, fern, violet, custom, tint, solid, columns, compact | Rendered preset and preference examples. Interactive Apply saves to the review profile. Session-only density and rail shortcuts need Apply to persist |

## Significant findings

P0 means a blocking failure, P1 a major workflow problem, P2 a substantial improvement and P3 a refinement. No P0 was established by these fixtures. Paths below start at [the GUI source](../../crates/marsa-gui/src). Each entry names the baseline evidence, owner, cause and cost of the intervention.

| ID and scope | Evidence and source | Observation, cause and user impact | Intervention, access and performance |
|---|---|---|---|
| P1-01 · Containers | main and detail · screens/containers/list.rs | A service failing health checks still reads Running. The list reduced lifecycle and health to one state. A developer can miss the failing target before opening details | Show health in text and retain project totals through filtering. The warning survives collapse. Calculate once per changed projection |
| P1-02 · Containers | multi, confirm and preview hidden · screens/containers/list.rs and removal.rs | Selection survives a filter. The old count and eligibility include unseen targets without identifying how many are hidden. The confirmation remains a safeguard | Give the hidden count beside the selected count. Preserve explicit names, environment and force checks. Cache eligibility and count visible hits in one pass |
| P1-03 · shared | main, collapsed and palette · desktop/sidebar.rs and screens/containers/list.rs | Engine selection at the foot competes with a second identity above. A command magnifier resembles the adjacent list search. Choosing the wrong scope is consequential | Anchor identity to the engine, label Commands and keep local search in the page. Use distinct shortcuts, localized accessible names and existing entities |
| P2-01 · shared | main and minimum · desktop/mod.rs, screens/table/view_rail.rs | The page and window both compose titles and utility controls. Four permanent view choices and repeated prose reduce room for identifiable names | Shared header, one mode menu and aligned columns. The menu costs one extra activation. Verify focus at small sizes. Avoid extra view subscriptions |
| P2-02 · shared | main, Images and Settings · desktop/background.rs and screens/table/shell.rs | Layered background and near-identical wells blur boundaries between chrome, controls and data. The eye has to traverse repeated edges and status fills | One quiet reading surface, bounded native rail wash, thin separators and explicit labels. Check custom contrast in both themes. No bitmap wallpaper in preview |
| P2-03 · Containers | long, minimum and Arabic main · screens/containers/list.rs | A narrow table shortens long technical names. A full image, status and port compete for width. A truncated service can resemble its neighbour | Drop ID then age, stack health where possible and keep full ID in the menu. Isolate bidirectional text. Truncation still needs a full-name access test before release |
| P2-04 · shared | Overview, Activity, Reports and offline · desktop/overview.rs and screens/system | Large quiet regions and empty counters compete with the recovery path when data is absent. Some absence comes from the fixture | Review with a disconnected and a real healthy engine. Give cause, next action and a status announcement. Reuse idle subscriptions. Deferred |
| P2-05 · Settings | settings-General, settings-Logs, settings-Sharing · screens/system/settings | Global preferences, operational controls and endpoint configuration span two navigation levels. It is difficult to preview a change against real data | Stage visual choices beside the resource with Apply, Cancel and Reset. Keep security edits in Settings. Restore focus. Persist once off the UI thread |
| P2-06 · resources | Images, Networks, Volumes and Compose · screens/resources and table | Several command and column systems express similar list work. A local redesign of each toolbar risks diverging search, selection and RTL order | Adopt the page contract incrementally. Keep per-resource eligibility and virtual rows. Recheck keyboard order and row costs for each migration |
| P3-01 · shared | main and collapsed · desktop/sidebar.rs | Repeated identity and small unlabeled icons give little indication of keyboard entry points during a long session | One mark, a readable command hint, restrained selection and labelled icon targets. No looping animation |

### Heuristic critique

On a 0–4 reviewer scale (0 missing, 2 inconsistent, 4 strong), the baseline scored 2 for hierarchy, 3 for typography, 2 for colour and surfaces, 2 for workflow clarity and 2 for adaptation. These are qualitative judgements. In Nielsen terms the strongest behaviours were prevention of destructive errors, user control through cancellation and keyboard flexibility. Visibility of system status and recognition of available actions were weaker. The proposal improves those two through the engine anchor, project health, explicit command entry and visible selection scope. Learnability of icons, long-session comfort, help and recovery under real faults need operator trials.

The first inspiration image suggested a quiet surround with a continuous reading area. The second suggested colour at meaningful group boundaries. Marsa uses a warm rail, semantic activity marks and small service ratios. Financial cards, oversized project tiles and decoration would push failing containers below the fold.

[GNOME sidebar guidance](https://developer.gnome.org/hig/patterns/nav/sidebars.html) informed the stable route list. [Zed’s command palette](https://zed.dev/docs/command-palette) informed visible shortcut discovery and [Raycast’s action panel](https://manual.raycast.com/action-panel) informed the split between a frequent action and the contextual menu. [Linear’s board layouts](https://linear.app/docs/board-layout) informed the separation between grouping and the underlying resource. A project index keeps the container table scannable while retaining alternate views.
