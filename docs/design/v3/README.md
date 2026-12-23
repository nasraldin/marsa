# M6-17 · Choose a workspace

**Native preview for owner review.** The owner asked to retain Lagoon, Studio and Tide, and evaluate a fourth choice. [D-045](../../15-decisions.md#d-045-retain-multiple-workspace-styles-in-the-isolated-preview) records that decision. I recommend **Harbor** for the first evaluation. It fits all ten rows in this comparison, keeps destinations labeled, and makes the unhealthy service one click away. The owner still decides the visuals, production default and rollout separately. The shipping UI and onboarding remain unchanged.

[Shared shell and developer guide](architecture.md) · [Table and Cards decision matrix](resources.md) · [Timing and memory](performance.md) · [CoreAnalytics investigation](coreanalytics.md) · [V2 comparison](../v2/README.md) · [V1 review](../README.md)

## Harbor engine picker

The engine now sits above the routes. Search begins 8 px inside the page edge and follows it as navigation collapses. The toggle, style picker and Appearance stay together at the other end. Compare the original header with the current sidebar or [review the intermediate version](https://github.com/nasraldin/marsa/blob/ca1c7d724b27cd216e259d927fdd7a4c65a66ed3/docs/design/v3/README.md#harbor-engine-picker).

| Variant | Header at 3907e01f | Current preview |
|---|---|---|
| العربية · فاتح | [![Header ar-light](captures/harbor-ar-light.jpg)](captures/harbor-ar-light.jpg) | [![Sidebar ar-light](captures/current-harbor-ar-light.jpg)](captures/current-harbor-ar-light.jpg) |
| العربية · داكن | [![Header ar-dark](captures/harbor-ar-dark.jpg)](captures/harbor-ar-dark.jpg) | [![Sidebar ar-dark](captures/current-harbor-ar-dark.jpg)](captures/current-harbor-ar-dark.jpg) |
| English · Light | [![Header en-light](captures/harbor-en-light.jpg)](captures/harbor-en-light.jpg) | [![Sidebar en-light](captures/current-harbor-en-light.jpg)](captures/current-harbor-en-light.jpg) |
| English · Dark | [![Header en-dark](captures/harbor-en-dark.jpg)](captures/harbor-en-dark.jpg) | [![Sidebar en-dark](captures/current-harbor-en-dark.jpg)](captures/current-harbor-en-dark.jpg) |

## Engine placement across workspaces

The [shared picker](../../../crates/marsa-gui/src/desktop/sidebar.rs) stays pinned when the routes scroll. Lagoon starts with icons. Studio and Harbor start with labels. Tide puts the engine and routes in the native title bar and the commands directly above the page. Use ⌘B to toggle labels where space allows.

Expanded navigation uses the [English or Arabic artwork](../../../assets/brand/logo) for the current appearance. [Icon mode](captures/current-harbor-collapsed-en-dark.jpg) keeps the mark. A running engine is in color and pulses on activation and while hovered. A [stopped engine](captures/current-harbor-stopped-ar-dark.jpg) has a still grayscale mark and a state glyph. Hover or use the accessibility label for the exact status. The wordmark and external provider logos stay unchanged.

## Same data, same task

Each workspace shows the same ten synthetic services at 1440 × 900 with comfortable spacing, default text and grouped Table. The first four rows are native macOS windows. The controls below them are native GPUI gallery captures with Reduce Motion enabled and no window chrome. JPEGs are proportional reductions from 2× PNGs. The earlier Cards, relaunch and performance evidence predates this toolbar.

| Workspace | English · Light | English · Dark | العربية · فاتح | العربية · داكن |
|---|---|---|---|---|
| **Lagoon** | [![Lagoon en-light](captures/current-lagoon-en-light.jpg)](captures/current-lagoon-en-light.jpg) | [![Lagoon en-dark](captures/current-lagoon-en-dark.jpg)](captures/current-lagoon-en-dark.jpg) | [![Lagoon ar-light](captures/current-lagoon-ar-light.jpg)](captures/current-lagoon-ar-light.jpg) | [![Lagoon ar-dark](captures/current-lagoon-ar-dark.jpg)](captures/current-lagoon-ar-dark.jpg) |
| **Studio** | [![Studio en-light](captures/current-studio-en-light.jpg)](captures/current-studio-en-light.jpg) | [![Studio en-dark](captures/current-studio-en-dark.jpg)](captures/current-studio-en-dark.jpg) | [![Studio ar-light](captures/current-studio-ar-light.jpg)](captures/current-studio-ar-light.jpg) | [![Studio ar-dark](captures/current-studio-ar-dark.jpg)](captures/current-studio-ar-dark.jpg) |
| **Tide** | [![Tide en-light](captures/current-tide-en-light.jpg)](captures/current-tide-en-light.jpg) | [![Tide en-dark](captures/current-tide-en-dark.jpg)](captures/current-tide-en-dark.jpg) | [![Tide ar-light](captures/current-tide-ar-light.jpg)](captures/current-tide-ar-light.jpg) | [![Tide ar-dark](captures/current-tide-ar-dark.jpg)](captures/current-tide-ar-dark.jpg) |
| **Harbor** | [![Harbor en-light](captures/current-harbor-en-light.jpg)](captures/current-harbor-en-light.jpg) | [![Harbor en-dark](captures/current-harbor-en-dark.jpg)](captures/current-harbor-en-dark.jpg) | [![Harbor ar-light](captures/current-harbor-ar-light.jpg)](captures/current-harbor-ar-light.jpg) | [![Harbor ar-dark](captures/current-harbor-ar-dark.jpg)](captures/current-harbor-ar-dark.jpg) |

## Shared controls

Use ⌥⌘A to open the Colors and Layout tabs, ⌥⌘S for workspace style, and ⌘K for search. Onboarding and Appearance share the same theme, preset and row spacing controls. Primary actions use the selected accent’s deeper stop with white text on light surfaces and its brighter stop with ink text on dark surfaces.

| Screen | English · Light | English · Dark | العربية · فاتح | العربية · داكن |
|---|---|---|---|---|
| **Onboarding** | [![Onboarding en-light](captures/current-onboarding-en-light.jpg)](captures/current-onboarding-en-light.jpg) | [![Onboarding en-dark](captures/current-onboarding-en-dark.jpg)](captures/current-onboarding-en-dark.jpg) | [![Onboarding ar-light](captures/current-onboarding-ar-light.jpg)](captures/current-onboarding-ar-light.jpg) | [![Onboarding ar-dark](captures/current-onboarding-ar-dark.jpg)](captures/current-onboarding-ar-dark.jpg) |
| **Personalization** | [![Personalization en-light](captures/current-onboarding-colors-en-light.jpg)](captures/current-onboarding-colors-en-light.jpg) | [![Personalization en-dark](captures/current-onboarding-colors-en-dark.jpg)](captures/current-onboarding-colors-en-dark.jpg) | [![Personalization ar-light](captures/current-onboarding-colors-ar-light.jpg)](captures/current-onboarding-colors-ar-light.jpg) | [![Personalization ar-dark](captures/current-onboarding-colors-ar-dark.jpg)](captures/current-onboarding-colors-ar-dark.jpg) |
| **Colors** | [![Colors en-light](captures/current-tide-appearance-en-light.jpg)](captures/current-tide-appearance-en-light.jpg) | [![Colors en-dark](captures/current-tide-appearance-en-dark.jpg)](captures/current-tide-appearance-en-dark.jpg) | [![Colors ar-light](captures/current-tide-appearance-ar-light.jpg)](captures/current-tide-appearance-ar-light.jpg) | [![Colors ar-dark](captures/current-tide-appearance-ar-dark.jpg)](captures/current-tide-appearance-ar-dark.jpg) |
| **Layout** | [![Layout en-light](captures/current-tide-layout-en-light.jpg)](captures/current-tide-layout-en-light.jpg) | [![Layout en-dark](captures/current-tide-layout-en-dark.jpg)](captures/current-tide-layout-en-dark.jpg) | [![Layout ar-light](captures/current-tide-layout-ar-light.jpg)](captures/current-tide-layout-ar-light.jpg) | [![Layout ar-dark](captures/current-tide-layout-ar-dark.jpg)](captures/current-tide-layout-ar-dark.jpg) |

The [native checks](../../../crates/marsa-gui/src/desktop/review.rs) click both ends of search before and after toggling navigation, open the engine menu, switch styles and open Appearance in every layout, language and appearance. The gallery includes minimum windows and larger text. The controls tour exercises keyboard shortcuts on a native window. Set `MARSA_REVIEW_TOUR=controls` on the isolated interactive executable to record that sequence.

| Choice | Best fit | Trade-off |
|---|---|---|
| [Lagoon](captures/lagoon-cards-en-light.jpg) | Monitor a small environment. The icon rail opens space for a collapsible running fraction and clickable legend. The sheet gives long image tags more width. | Icons rely more on tooltips. The legend gives up space first on small displays. |
| [Studio](captures/studio-cards-ar-light.jpg) | Work through many actions with a labeled sidebar, commands, lifecycle tabs and state chips. The sidebar follows the theme. | The full-height rail uses a column. Cards showed the highest draw cost at 50,000. |
| [Tide](captures/tide-cards-en-dark.jpg) | Compare long technical fields across a wide table. The wave stays behind navigation and restrained project tints identify groups. | Horizontal navigation uses a second row. Labels give way to icons earlier as routes grow. |
| [Harbor](captures/harbor-cards-ar-dark.jpg) | Keep the active engine, command search, labeled routes, diagnosis tabs and project ratios visible together. Warm and cool stops join the header and sidebar. | Less width than Tide. The optional inventory summary needs extra room. |

The first reference suggested the inset work surface, soft surround and selective use of a strong summary. The second suggested the use of project identity, counts and focused filters. Marsa uses its own Manta vector, IBM Plex, project marks and semantic roles. The running fraction comes from the complete project. State and health are distinct. No decorative service logos require network access.

## Make Marsa yours · اجعل مرسى على ذوقك

The [Arabic dark window](captures/current-onboarding-ar-dark.jpg) shows the same four named choices. Pick a miniature or use ↑ and ↓ or 1–4. Continue, skip, restore the recommendations or enter Colors and spacing for System, Light, Dark, accent and density. Return without losing the draft. No account or live engine is involved.

In Settings → Appearance, choose Workspace style. ⌥⌘A opens [Appearance](captures/current-tide-appearance-en-light.jpg) and ⌥⌘S opens [the picker](captures/current-style-selector-en-light.jpg) directly. Try a different style, then Previous style, Back to Appearance, Apply or Escape. ⌘Enter confirms valid edits. ⌘B toggles labels. Inspect [the minimum selector](captures/style-min-ar-dark.jpg), [custom colors](captures/current-custom-editor-ar-dark.jpg), [a saved profile after relaunch](captures/restored.jpg) and [view options](captures/view-options-en-dark.jpg).

| Harbor with unhealthy filter | Same window after switching to Studio |
|---|---|
| ![Hidden rows before](captures/switch-en-light.jpg) | ![Same selection and filter](captures/switched-en-light.jpg) |

Three selected services remain hidden. Prometheus is running and unhealthy. Clearing filters must recover the selected IDs. Confirm the intended targets in [the Arabic removal dialog](captures/confirm-ar-light.jpg) before any destructive action. The isolated fixture acts on in-memory rows and never connects to a daemon.

| V2 Stop and row selection | V3 Stop and row selection |
|---|---|
| ![V2 hollow Stop](captures/before-stop.jpg) | ![V3 filled Stop in round control](captures/studio-en-light.jpg) |

Use Table for technical comparisons and bulk work. Choose Cards to compare service health with its project's status and available resource samples. [Narrow Cards](captures/harbor-cards-min-en-light.jpg) · [Long names](captures/harbor-cards-long-ar-dark.jpg) · [Table samples](captures/harbor-metrics-en-light.jpg) · [Compact](captures/harbor-compact-ar-dark.jpg) · [Collapsed](captures/harbor-collapsed-en-light.jpg) · [Large text](captures/harbor-large-text-ar-light.jpg) · [Wide](captures/harbor-wide-en-light.jpg). Table uses column order and width presets. It retains grouping and stacked images as options. The production choices remain available. Samples only represent the local synthetic dataset.

## Render review and fixes

Impeccable's Operate review focused on finding a failing service while preserving its project and command context. Independent reviews covered selector clarity and accessibility, resource workflow and projection ownership, and performance and lifecycle. The comparisons used actual renders of the original, V1, V2 and new preview on this Mac. The earlier raw briefs and uncommitted review folders were unavailable. The repository design documents, commit history, native images and PR records provided the historical evidence.

1. [First pass](captures/pass1.jpg) examined shape, typography, brand balance and selection. Harbor initially lost the tenth service below the fold. Studio Arabic put New container near the native controls. Reduced the header cost, kept labeled navigation and reserved top space in Studio. The preview leaves native controls in their platform positions.
2. [Second pass](captures/pass2.jpg) examined diagnosis and personalization. Gave image tags more room, separated checked rows from the circular Stop action, removed meaningless bars for unavailable readings, and used a denser grid on short displays. The popup could disappear after switching appearance. Scoping its identity and testing a real Cards click fixed that regression.
3. [Third pass](captures/pass3.jpg) covered all 16 Table and 16 Cards combinations, narrow and wide windows, compact rows, scaled text, RTL labels, keyboard, menus and dialog states. The final selector uses a radio group and keeps the selected entry reachable. Added an overlay separator and tested Gradient reverse, Soften and Apply with the keyboard. The baseline already contained V2's fixed-width pointer correction.
4. **Native startup and relaunch.** A pass-three interactive process aborted while opening onboarding. The stack was `review::workspace → Desktop::select_style → WindowState::read`. The hidden gallery always mounted Root first and missed this path. Waiting for the first mounted frame fixed the failure. A new process test exercises startup. A second recording exposed an unhandled ⌘Enter inside Appearance. After adding it, the native gallery asserted both flags after Apply. A new process loaded Studio, Arabic, Ocean, Dark, compact rows, collapsed navigation and both gradient options.

## Accessibility and direction

On the actual macOS window an AXUIElement probe activated the AccessKit tree and queried it again after the initial update. The Arabic picker exposed a named AXRadioGroup with four named AXRadioButtons. المرفأ had keyboard focus. The English Studio row exposed separate AXCheckBox “Select atlas-api-1” and AXButton “Stop atlas-api-1”. The [pinned adapter](../../../third-party/gpui/accesskit_macos-0.27.3/src/node.rs) maps those roles. The first query only exposed native window chrome.

In both languages the product mark and transport controls keep their orientation. The sidebar, reading order and actions mirror. Image references and port pairs keep their technical order. The gallery exercises focus, cancel, control positions, command-palette return, dialog exclusion and the filter result. The design uses labels and glyphs alongside color and no continuous background animation. Token tests cover contrast, including custom settings. Full VoiceOver narration, increased-contrast and reduced-motion system overrides and all input methods still need human qualification. This review did not change system preferences.

## Reproduction and review package

Follow [the build prerequisites and commands](../../../tests/bench/README.md#desktop-design-review). The interactive launch uses a temporary home, disposable socket and a separate appearance profile. Omit the style argument to restore a saved review.

```sh
./tests/bench/review.sh onboarding ar-dark harbor
./tests/bench/review.sh interactive en-light lagoon
./tests/bench/review.sh interactive en-light studio
./tests/bench/review.sh interactive en-light tide
./tests/bench/review.sh interactive en-light harbor
./tests/bench/review.sh gallery
```

The latest local package is `target/qualification/v3/current/review/index.html`. The earlier package remains at `target/qualification/v3/review/index.html`. It was rebuilt on this machine using the preserved historical revisions. Open it offline, compare releases side by side, switch locale or scene, and click either image to see its original resolution. The silent video is a scripted native session captured from the review PID's own window. It uses GPUI keyboard dispatch and fixture actions, including injected search and selection. It is separate from the rendering benchmarks.

To reproduce the package, collect the historical galleries as `original-images`, `v1-images`, `v2-images`, and the current gallery as `v3-images` under one directory. Use the qualifying revision listed in [the measurements](performance.md). Add optional `pass1-images`, `pass2-images` and `pass3-images`. Save the 16 chrome-bearing windows in `windows` with names such as `harbor-ar-dark.png`. Record the isolated interactive executable with `MARSA_REVIEW_TOUR=1`, save `tour.mp4`, and capture `onboarding-native.png` and `restored.png`. Run `python3 tests/bench/review-package.py target/qualification/v3` with Python, Node and FFmpeg available. The [generator](../../../tests/bench/review-package.py) validates PNG chunks, variant sets, JavaScript syntax and video decoding. Keep the full package local. Only scaled native evidence and sanitized measurements are versioned.

## Verification and next gate

For the toolbar and controls update, the locked preview build, default GUI check, formatting, preview Clippy, 103 library tests and the 664-frame native gallery passed locally. The native host initially took keyboard focus after creating the desktop. Restoring desktop focus after mount made the shortcuts available before the first click. The review tour checks both navigation states, Appearance, style selection and Escape. The pulse now finishes after four seconds unless the pointer stays on the engine. The earlier timing series does not qualify the updated controls.

In the earlier V3 review, the locked release desktop build, qualification executable, formatting, workspace check, both Clippy configurations, brand validation, preview library tests and workspace tests passed locally. A concurrent build first consumed an outdated compiled core. A later run lacked a port-owner result under load. The owner lookup has a one-second deadline. The isolated retry and full rerun passed without changing that check. Platform-dependent ignored tests remain outside this evidence.

The next decision belongs to the owner. Choose whether Harbor is the recommended starting point and which visual changes remain. Only after separate authorization should a later task qualify live service continuity, assistive technology, prolonged stability and the migration sequence in [the original review](../README.md#acceptance-and-migration-order). No default or production onboarding change is part of this review.
