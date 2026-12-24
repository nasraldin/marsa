# M6-17 · Choose a workspace

**Native preview for owner review.** The owner asked to retain Lagoon, Studio and Tide, and evaluate a fourth choice. [D-045](../../15-decisions.md#d-045-retain-multiple-workspace-styles-in-the-isolated-preview) records that decision. I recommend **Harbor** for the first evaluation. It fits all ten rows in this comparison, keeps destinations labeled, and makes the unhealthy service one click away. The owner still decides the visuals, production default and rollout separately. The workspace designs remain opt-in. The [hardening review](hardening/README.md) covers shared passive startup, setup and sampling corrections.

[Shared shell and developer guide](architecture.md) · [Table and Cards decision matrix](resources.md) · [Timing and memory](performance.md) · [CoreAnalytics investigation](coreanalytics.md) · [V2 comparison](../v2/README.md) · [V1 review](../README.md)

## Operational Overview · نظرة عامة

The [shared dashboard](../../../crates/marsa-gui/src/desktop/overview/dashboard.rs) starts with the selected engine and any actions that need attention. Follow a status count to a filtered list, open a Compose project, or select a container to inspect it. The star pins a project or container in the current environment. The terminal icon opens the existing terminal tab. Storage review leads to the existing confirmation flow.

These native captures use the same labeled fixture in every workspace. The local Docker review uses separate, private data.

| Workspace | English light | English dark | العربية · فاتح | العربية · داكن |
|---|---|---|---|---|
| Harbor | [![Harbor · en-light](captures/harbor-overview-en-light.jpg)](captures/harbor-overview-en-light.jpg) | [![Harbor · en-dark](captures/harbor-overview-en-dark.jpg)](captures/harbor-overview-en-dark.jpg) | [![Harbor · ar-light](captures/harbor-overview-ar-light.jpg)](captures/harbor-overview-ar-light.jpg) | [![Harbor · ar-dark](captures/harbor-overview-ar-dark.jpg)](captures/harbor-overview-ar-dark.jpg) |
| Studio | [![Studio · en-light](captures/studio-overview-en-light.jpg)](captures/studio-overview-en-light.jpg) | [![Studio · en-dark](captures/studio-overview-en-dark.jpg)](captures/studio-overview-en-dark.jpg) | [![Studio · ar-light](captures/studio-overview-ar-light.jpg)](captures/studio-overview-ar-light.jpg) | [![Studio · ar-dark](captures/studio-overview-ar-dark.jpg)](captures/studio-overview-ar-dark.jpg) |
| Tide | [![Tide · en-light](captures/tide-overview-en-light.jpg)](captures/tide-overview-en-light.jpg) | [![Tide · en-dark](captures/tide-overview-en-dark.jpg)](captures/tide-overview-en-dark.jpg) | [![Tide · ar-light](captures/tide-overview-ar-light.jpg)](captures/tide-overview-ar-light.jpg) | [![Tide · ar-dark](captures/tide-overview-ar-dark.jpg)](captures/tide-overview-ar-dark.jpg) |
| Lagoon | [![Lagoon · en-light](captures/lagoon-overview-en-light.jpg)](captures/lagoon-overview-en-light.jpg) | [![Lagoon · en-dark](captures/lagoon-overview-en-dark.jpg)](captures/lagoon-overview-en-dark.jpg) | [![Lagoon · ar-light](captures/lagoon-overview-ar-light.jpg)](captures/lagoon-overview-ar-light.jpg) | [![Lagoon · ar-dark](captures/lagoon-overview-ar-dark.jpg)](captures/lagoon-overview-ar-dark.jpg) |

The default view follows the same conventions as the container page in each workspace.

- **Harbor** groups the busiest containers and project meters beside the two stacked charts.
- **Studio** puts two graphs side by side in the usage panel. A row of project cards follows the ranking and usage panels. Counts use status colours.
- **Tide** uses the space under the top navigation for three columns. Project tints and service segments match the container groups.
- **Lagoon** combines the running percentage, filters and resource shortcuts in one full-width summary above the workload panels. The ring counts each container once and uses its legend’s colours.

English places usage on the right and Arabic mirrors the columns. Both keep the newest reading at the chronological end of the graph. A short warning fits beside the engine when space permits. Narrow windows reduce the number of columns.

The first row keeps the total and nonempty lifecycle filters together. Health checks appear separately because a healthy container can also be running. Images, volumes, networks and stacks appear by default. Use the chevron to hide those shortcuts and the optional ring while keeping the counts by state. Compare the collapsed view in [Studio](captures/studio-overview-folded-en-dark.jpg), [Tide](captures/tide-overview-folded-ar-light.jpg), [Harbor](captures/harbor-overview-folded-en-light.jpg) and [Lagoon](captures/lagoon-overview-folded-ar-dark.jpg).

بيظهر إجمالي الحاويات مع الحالات اللي فيها حاويات فعلًا. نتيجة فحص الصحة منفصلة لأن الحاوية ممكن تكون شغالة وسليمة في نفس الوقت. الصور ووحدات التخزين والشبكات والمكدسات بتظهر من البداية. تقدر تطوي الاختصارات من السهم وتفضل حالات الحاويات ظاهرة.

When available, runtime capacity appears below the engine. Expand its details for the host capacity and connection controls. The top containers list shows CPU and memory together where both fit. The selected sort stays visible at smaller widths. All panels beside usage share its background and corners. The first network rate needs two comparable readings.

The three header commands use equal 40 × 40 targets. Hover for their localized names. Sliders open [Overview settings](captures/harbor-overview-settings-en-dark.jpg), the download icon opens Pull image, and the plus opens Create container. The engine and inventory chevrons reveal details in place. Use the chip and memory icons to change the ranking. The chevron beside them increases the list from three to five when more readings are available.

في هاربور، تظهر الحاويات والمشاريع جنب الرسوم. في الاستوديو، تظهر المشاريع في بطاقات تحت القراءات. في تايد، تتوزع البيانات على ثلاثة أعمدة وتظهر المشاريع بألوانها. في لاجون، بتظهر نسبة التشغيل والفلاتر والموارد في صف بعرض الصفحة فوق القوائم والرسوم. أحدث قراءة بتظهر عند الطرف اليمين للرسم في اللغتين. أيقونة التخصيص بتفتح إعدادات الصفحة، وسهم التنزيل بيفتح سحب صورة، وعلامة الجمع بتفتح إنشاء حاوية. استخدم السهم بجانب المحرك أو الموارد لعرض التفاصيل.

Settings → Appearance → Overview settings also opens the section controls. The eye changes visibility. Recent activity and disk usage are optional. Explicit saved order and visibility choices still apply. Reset restores the recommended layout and preserves pins. Cancel rolls back changes. Pinning a new item reveals Projects & pins.

Compare the [earlier layout](https://github.com/nasraldin/marsa/blob/28dd84788ac23f44e6d0cea72115ba883f91263b/docs/design/v3/README.md) with the [expanded view](captures/studio-overview-expanded-en-dark.jpg). The native scrollbar occupies the existing page inset in both directions. Compare a [narrow window](captures/harbor-overview-min-ar-light.jpg) with [all details open](captures/harbor-overview-expanded-min-ar-light.jpg).

[Monitoring off](captures/studio-overview-paused-en-light.jpg) keeps inventory and project shortcuts available for a manual refresh. [An inactive engine](captures/tide-overview-stopped-ar-dark.jpg) gives access to environment management and supported lifecycle actions. Opening Overview does not start Docker.

### Reading the measurements

- The Mac and runtime lines report separate capacities. Container CPU uses the Docker convention of 100% for one logical core. Container memory uses working sets with inactive file cache excluded when available. The graphs show trends within the selected interval. They scale independently. Missing readings stay missing.
- The network line measures container interfaces across consecutive readings. Newly seen containers, reset counters and gaps cannot contribute a rate. Each panel identifies partial coverage. Up to 48 running containers are sampled in listing order. Each metric ranks only rows with that reading.
- A nonzero exit indicates the recorded exit status. It cannot determine intent. Repeated restarts flag at least three restart events or three exits for one subject in two minutes. Resource warnings use 90% of a known budget.
- Activity includes only events the engine retains and the environment permits. Repetitive exec events share a summary. Activity shows the available retained history. Hiding Recent activity keeps Attention working when event collection and monitoring are enabled. Build events appear when the provider publishes them.
- Docker category totals may share layers. Overview shows reclaimable amounts only where the provider reports a valid estimate for that category. A low-space warning requires actual filesystem usage. A Docker allocation is not a free-space reading.
- The tested external Docker API did not expose a reliable engine start time. Open Engine details to see when the reading is unavailable. The desktop never infers it from container ages.

## Harbor engine picker

Open Environments at the foot of the sidebar to inspect the active environment, choose another connection or manage saved connections. Collapse sits immediately below it. Search follows the page edge with an 8 px inset. The wordmark is a passive image. Compare the original header with the current sidebar or [review the intermediate version](https://github.com/nasraldin/marsa/blob/ca1c7d724b27cd216e259d927fdd7a4c65a66ed3/docs/design/v3/README.md#harbor-engine-picker).

| Variant | Archive · header at 3907e01f | Current preview |
|---|---|---|
| العربية · فاتح | [Previous header · ar-light](captures/harbor-ar-light.jpg) | [![Sidebar ar-light](captures/current-harbor-ar-light.jpg)](captures/current-harbor-ar-light.jpg) |
| العربية · داكن | [Previous header · ar-dark](captures/harbor-ar-dark.jpg) | [![Sidebar ar-dark](captures/current-harbor-ar-dark.jpg)](captures/current-harbor-ar-dark.jpg) |
| English · Light | [Previous header · en-light](captures/harbor-en-light.jpg) | [![Sidebar en-light](captures/current-harbor-en-light.jpg)](captures/current-harbor-en-light.jpg) |
| English · Dark | [Previous header · en-dark](captures/harbor-en-dark.jpg) | [![Sidebar en-dark](captures/current-harbor-en-dark.jpg)](captures/current-harbor-en-dark.jpg) |

## Notifications and retained activity

Open the bell in any workspace. It shows the selected environment, the history window from its settings and the newest events first. A dot flags new warnings such as an unhealthy container or an out-of-memory event. Opening the panel clears the dot. Switch to Warnings to inspect them. Use Refresh for an immediate read or Open Activity to go to the full page. Escape returns to the workspace.

| Workspace | English light | English dark | العربية فاتح | العربية داكن |
|---|---|---|---|---|
| Lagoon | [Open](captures/lagoon-notifications-en-light.jpg) | [Open](captures/lagoon-notifications-en-dark.jpg) | [Open](captures/lagoon-notifications-ar-light.jpg) | [Open](captures/lagoon-notifications-ar-dark.jpg) |
| Studio | [Open](captures/studio-notifications-en-light.jpg) | [Open](captures/studio-notifications-en-dark.jpg) | [Open](captures/studio-notifications-ar-light.jpg) | [Open](captures/studio-notifications-ar-dark.jpg) |
| Tide | [Open](captures/tide-notifications-en-light.jpg) | [Open](captures/tide-notifications-en-dark.jpg) | [Open](captures/tide-notifications-ar-light.jpg) | [Open](captures/tide-notifications-ar-dark.jpg) |
| Harbor | [Open](captures/harbor-notifications-en-light.jpg) | [Open](captures/harbor-notifications-en-dark.jpg) | [Open](captures/harbor-notifications-ar-light.jpg) | [Open](captures/harbor-notifications-ar-dark.jpg) |

The captures use sample names and events. The bell can show up to 256 retained events from the engine. A busy environment may have a shorter history than the chosen time range. When repeated command events fill the entire list, [Containers](captures/lagoon-notifications-commands-en-dark.jpg) groups them by subject. The count is the number of events. Select All events to see individual timestamps.

Compare [warnings](captures/harbor-notifications-warnings-ar-dark.jpg), [large text](captures/studio-notifications-large-text-ar-light.jpg), [an empty history](captures/harbor-notifications-empty-en-light.jpg), [a failed read](captures/tide-notifications-failed-en-dark.jpg) and [a stopped engine](captures/lagoon-notifications-stopped-ar-light.jpg). Collection respects the environment’s activity preference. No command arguments or free-form health output appear.

## Engine placement across workspaces

The [shared picker](../../../crates/marsa-gui/src/desktop/sidebar/picker.rs) and the navigation toggle stay pinned when routes scroll. Compare [Harbor](captures/current-harbor-engine-en-dark.jpg), [Studio](captures/current-studio-engine-ar-light.jpg), [Lagoon](captures/current-lagoon-engine-en-light.jpg) and [Tide](captures/current-tide-engine-ar-dark.jpg). Tide keeps the pair at the end of its horizontal navigation row. After search, the toolbar groups workspace style, Appearance and Notifications into three equal icon buttons. Hover over the layers icon for the current style. The native window controls follow the language. Compare [Tide in Arabic](captures/current-tide-ar-dark.jpg) with [English at 1340 px](captures/current-tide-fit-en-dark.jpg). The latter shows Overview under the pointer beside the active Containers route.

In a native placement trial, the button beside the logo moved to a second row at icon width. The footer keeps the same point clickable in both states and leaves the engine menu independent of the brand. Use ⌘B when labels fit. At narrower widths, the button and keyboard shortcut preserve the saved choice until labels fit again. The old build failed both the footer click and the narrow-window shortcut regression checks. At 1340 px the first Tide trial clipped Settings. Adjusting route spacing and reserving the control pair fixed the fit.

Expanded navigation uses the [desktop status artwork](../../../assets/brand/status/README.md#desktop) with a fixed English or Arabic name. [Icon mode](captures/current-harbor-collapsed-en-dark.jpg) keeps the ray alone. On each app launch the ray can swim once for up to 3.4 seconds when the selected engine is running and the window is active. It then stays in color. Reduce Motion skips playback. A [stopped engine](captures/current-harbor-stopped-ar-dark.jpg) shows the grey ray. The environment control opens a scrollable menu with a provider mark, name and status per row. A green check identifies the selection independently of reachability. The settings icon opens Manage environments. The active provider uses the same artwork on Overview and in the bell. The brand stays passive and never opens a menu.

![Studio in Arabic at launch, during motion and at rest. The wordmark stays fixed.](captures/manta-launch-ar-light.png)

## Same data, same task

Each workspace shows the same ten synthetic services at 1440 × 900 with comfortable spacing, default text and grouped Table. The first four rows are native macOS windows. The controls below them are native GPUI gallery captures with Reduce Motion enabled and no window chrome. JPEGs are proportional reductions from 2× PNGs. All current examples use the same navigation. The archive links, the earlier review passes and the historical performance evidence predate this revision.

| Workspace | English · Light | English · Dark | العربية · فاتح | العربية · داكن |
|---|---|---|---|---|
| **Lagoon** | [![Lagoon en-light](captures/current-lagoon-en-light.jpg)](captures/current-lagoon-en-light.jpg) | [![Lagoon en-dark](captures/current-lagoon-en-dark.jpg)](captures/current-lagoon-en-dark.jpg) | [![Lagoon ar-light](captures/current-lagoon-ar-light.jpg)](captures/current-lagoon-ar-light.jpg) | [![Lagoon ar-dark](captures/current-lagoon-ar-dark.jpg)](captures/current-lagoon-ar-dark.jpg) |
| **Studio** | [![Studio en-light](captures/current-studio-en-light.jpg)](captures/current-studio-en-light.jpg) | [![Studio en-dark](captures/current-studio-en-dark.jpg)](captures/current-studio-en-dark.jpg) | [![Studio ar-light](captures/current-studio-ar-light.jpg)](captures/current-studio-ar-light.jpg) | [![Studio ar-dark](captures/current-studio-ar-dark.jpg)](captures/current-studio-ar-dark.jpg) |
| **Tide** | [![Tide en-light](captures/current-tide-en-light.jpg)](captures/current-tide-en-light.jpg) | [![Tide en-dark](captures/current-tide-en-dark.jpg)](captures/current-tide-en-dark.jpg) | [![Tide ar-light](captures/current-tide-ar-light.jpg)](captures/current-tide-ar-light.jpg) | [![Tide ar-dark](captures/current-tide-ar-dark.jpg)](captures/current-tide-ar-dark.jpg) |
| **Harbor** | [![Harbor en-light](captures/current-harbor-en-light.jpg)](captures/current-harbor-en-light.jpg) | [![Harbor en-dark](captures/current-harbor-en-dark.jpg)](captures/current-harbor-en-dark.jpg) | [![Harbor ar-light](captures/current-harbor-ar-light.jpg)](captures/current-harbor-ar-light.jpg) | [![Harbor ar-dark](captures/current-harbor-ar-dark.jpg)](captures/current-harbor-ar-dark.jpg) |

## Page corners · زوايا الصفحة

Open Appearance → Layout and choose a shape. Preview it on the current page, press Escape to cancel or Apply to keep it across all four workspaces. Existing profiles start with Balanced. Controls retain their own shape and hit area.

These crops show the same Studio page at the same scale. In reading order, compare [Subtle · خفيفة · 14 px](captures/current-studio-subtle-en-dark.jpg), [Balanced · متوسطة · 26 px](captures/current-studio-en-dark.jpg) and [Soft · كبيرة · 36 px](captures/current-studio-soft-en-dark.jpg).

![Subtle, Balanced and Soft page corners in English](captures/studio-page-corners-en-dark.png)
![زوايا الصفحة في الاستوديو من اليمين إلى اليسار، خفيفة ومتوسطة وكبيرة](captures/studio-page-corners-ar-dark.png)

## Shared controls

Use ⌥⌘A to open the Colors and Layout tabs, ⌥⌘S for workspace style, and ⌘K for search. Onboarding and Appearance share the same theme, preset, page corner and row spacing controls. Primary actions use the selected accent’s deeper stop with white text on light surfaces and its brighter stop with ink text on dark surfaces.

| Screen | English · Light | English · Dark | العربية · فاتح | العربية · داكن |
|---|---|---|---|---|
| **Onboarding** | [![Onboarding en-light](captures/current-onboarding-en-light.jpg)](captures/current-onboarding-en-light.jpg) | [![Onboarding en-dark](captures/current-onboarding-en-dark.jpg)](captures/current-onboarding-en-dark.jpg) | [![Onboarding ar-light](captures/current-onboarding-ar-light.jpg)](captures/current-onboarding-ar-light.jpg) | [![Onboarding ar-dark](captures/current-onboarding-ar-dark.jpg)](captures/current-onboarding-ar-dark.jpg) |
| **Personalization** | [![Personalization en-light](captures/current-onboarding-colors-en-light.jpg)](captures/current-onboarding-colors-en-light.jpg) | [![Personalization en-dark](captures/current-onboarding-colors-en-dark.jpg)](captures/current-onboarding-colors-en-dark.jpg) | [![Personalization ar-light](captures/current-onboarding-colors-ar-light.jpg)](captures/current-onboarding-colors-ar-light.jpg) | [![Personalization ar-dark](captures/current-onboarding-colors-ar-dark.jpg)](captures/current-onboarding-colors-ar-dark.jpg) |
| **Colors** | [![Colors en-light](captures/current-tide-appearance-en-light.jpg)](captures/current-tide-appearance-en-light.jpg) | [![Colors en-dark](captures/current-tide-appearance-en-dark.jpg)](captures/current-tide-appearance-en-dark.jpg) | [![Colors ar-light](captures/current-tide-appearance-ar-light.jpg)](captures/current-tide-appearance-ar-light.jpg) | [![Colors ar-dark](captures/current-tide-appearance-ar-dark.jpg)](captures/current-tide-appearance-ar-dark.jpg) |
| **Style menu** | [![Lagoon style menu en-light](captures/current-lagoon-style-menu-en-light.jpg)](captures/current-lagoon-style-menu-en-light.jpg) | [![Harbor style menu en-dark](captures/current-harbor-style-menu-en-dark.jpg)](captures/current-harbor-style-menu-en-dark.jpg) | [![Tide style menu ar-light](captures/current-tide-style-menu-ar-light.jpg)](captures/current-tide-style-menu-ar-light.jpg) | [![Studio style menu ar-dark](captures/current-studio-style-menu-ar-dark.jpg)](captures/current-studio-style-menu-ar-dark.jpg) |
| **Layout** | [![Layout en-light](captures/current-tide-layout-en-light.jpg)](captures/current-tide-layout-en-light.jpg) | [![Layout en-dark](captures/current-tide-layout-en-dark.jpg)](captures/current-tide-layout-en-dark.jpg) | [![Layout ar-light](captures/current-tide-layout-ar-light.jpg)](captures/current-tide-layout-ar-light.jpg) | [![Layout ar-dark](captures/current-tide-layout-ar-dark.jpg)](captures/current-tide-layout-ar-dark.jpg) |

[Back, Cancel and Apply](captures/current-style-selector-ar-dark.jpg) keep their text beside their icons. Directional arrows mirror in Arabic. [Search focus](captures/current-matching-en-light.jpg) has space for the whole outline.

In Appearance, click the miniature, name or chevron to open the style menu. A green circle with a check identifies the current draft. The menu uses the same 14 px corner radius as the trigger. The thumbnails and larger examples use the saved navigation setting for each layout and the available window size. Compare [Lagoon’s summary](captures/current-style-lagoon-en-light.jpg), [Studio’s tabs](captures/current-onboarding-studio-ar-dark.jpg) and [Tide’s header](captures/current-style-tide-en-dark.jpg). Choose a layout to preview it with the rest of your edits. Apply saves the draft. Cancel restores the previous settings. Escape closes the open menu first. The toolbar still opens the full style comparison.

The [native checks](../../../crates/marsa-gui/src/desktop/review.rs) click the brand to check that it stays passive, click both ends of search before and after toggling navigation, open the separate environment menu, switch styles and open Appearance in every layout, language and appearance. The gallery includes minimum windows and larger text. The 16 style menu cases open the row in both directions and themes, select by pointer or keyboard and cancel the draft. Tide runs at 960 × 600. The controls tour exercises keyboard shortcuts on a native window. Set `MARSA_REVIEW_TOUR=controls` on the isolated interactive executable to record that sequence.

| Choice | Best fit | Trade-off |
|---|---|---|
| [Lagoon](captures/current-lagoon-cards-en-light.jpg) | Monitor a small environment. The icon rail opens space for a collapsible running fraction and clickable legend. The sheet gives long image tags more width. | Icons rely more on tooltips. The legend gives up space first on small displays. |
| [Studio](captures/current-studio-cards-ar-light.jpg) | Work through many actions with a labeled sidebar, commands, lifecycle tabs and state chips. The sidebar follows the theme. | The full-height rail uses a column. Cards showed the highest draw cost at 50,000. |
| [Tide](captures/current-tide-cards-en-dark.jpg) | Compare long technical fields across a wide table. The wave stays behind navigation and restrained project tints identify groups. | Horizontal navigation uses a second row. Labels give way to icons earlier as routes grow. |
| [Harbor](captures/current-harbor-cards-ar-dark.jpg) | Keep the active engine, command search, labeled routes, diagnosis tabs and project ratios visible together. Warm and cool stops join the header and sidebar. | Less width than Tide. The optional inventory summary needs extra room. |

The first reference suggested the inset work surface, soft surround and selective use of a strong summary. The second suggested the use of project identity, counts and focused filters. Marsa uses its own Manta vector, IBM Plex, project marks and semantic roles. The running fraction comes from the complete project. State and health are distinct. No decorative service logos require network access.

## Make Marsa yours · اجعل مرسى على ذوقك

The [Arabic dark window](captures/current-onboarding-ar-dark.jpg) shows the same four named choices. Pick a miniature or use ↑ and ↓ or 1–4. Continue, skip, restore the recommendations or choose Customize appearance to set the theme, accent, page corners and density. Return without losing the draft. No account or live engine is involved.

In Settings → Appearance, choose Workspace style. ⌥⌘A opens [Appearance](captures/current-tide-appearance-en-light.jpg) and ⌥⌘S opens [the picker](captures/current-style-selector-en-light.jpg) directly. Try a different style, then Previous style, Back to Appearance, Apply or Escape. ⌘Enter confirms valid edits. ⌘B toggles labels. Inspect [the minimum selector](captures/current-style-min-ar-dark.jpg), [custom colors](captures/current-custom-editor-ar-dark.jpg), [an earlier saved profile after relaunch](captures/current-restored.jpg) and [view options](captures/current-view-options-en-dark.jpg).

| Harbor with unhealthy filter | Same window after switching to Studio |
|---|---|
| ![Hidden rows before](captures/current-switch-en-light.jpg) | ![Same selection and filter](captures/current-switched-en-light.jpg) |

Three selected services remain hidden. Prometheus is running and unhealthy. Clearing filters must recover the selected IDs. Confirm the intended targets in [the Arabic removal dialog](captures/current-confirm-ar-light.jpg) before any destructive action. The isolated fixture acts on in-memory rows and never connects to a daemon.

| V2 Stop and row selection | V3 Stop and row selection |
|---|---|
| ![V2 hollow Stop](captures/before-stop.jpg) | ![V3 filled Stop in round control](captures/current-studio-en-light.jpg) |

Use Table for technical comparisons and bulk work. Choose Cards to compare service health with its project's status and available resource samples. [Narrow Cards](captures/current-harbor-cards-min-en-light.jpg) · [Long names](captures/current-harbor-cards-long-ar-dark.jpg) · [Table samples](captures/current-harbor-metrics-en-light.jpg) · [Compact](captures/current-harbor-compact-ar-dark.jpg) · [Collapsed](captures/current-harbor-collapsed-en-light.jpg) · [Large text](captures/current-harbor-large-text-ar-light.jpg) · [Wide](captures/current-harbor-wide-en-light.jpg). Table uses column order and width presets. It retains grouping and stacked images as options. The production choices remain available. Samples only represent the local synthetic dataset.

## Render review and fixes

The first three passes below are archived builds. They retain the earlier status text and placement for comparison.

Impeccable's Operate review focused on finding a failing service while preserving its project and command context. Independent reviews covered selector clarity and accessibility, resource workflow and projection ownership, and performance and lifecycle. The comparisons used actual renders of the original, V1, V2 and new preview on this Mac. The earlier raw briefs and uncommitted review folders were unavailable. The repository design documents, commit history, native images and PR records provided the historical evidence.

1. [First pass](captures/pass1.jpg) examined shape, typography, brand balance and selection. Harbor initially lost the tenth service below the fold. Studio Arabic put New container near the native controls. Reduced the header cost, kept labeled navigation and reserved top space in Studio. The preview leaves native controls in their platform positions.
2. [Second pass](captures/pass2.jpg) examined diagnosis and personalization. Gave image tags more room, separated checked rows from the circular Stop action, removed meaningless bars for unavailable readings, and used a denser grid on short displays. The popup could disappear after switching appearance. Scoping its identity and testing a real Cards click fixed that regression.
3. [Third pass](captures/pass3.jpg) covered all 16 Table and 16 Cards combinations, narrow and wide windows, compact rows, scaled text, RTL labels, keyboard, menus and dialog states. The final selector uses a radio group and keeps the selected entry reachable. Added an overlay separator and tested Gradient reverse, Soften and Apply with the keyboard. The baseline already contained V2's fixed-width pointer correction.
4. **Native startup and relaunch.** A pass-three interactive process aborted while opening onboarding. The stack was `review::workspace → Desktop::select_style → WindowState::read`. The hidden gallery always mounted Root first and missed this path. Waiting for the first mounted frame fixed the failure. A new process test exercises startup. A second recording exposed an unhandled ⌘Enter inside Appearance. After adding it, the native gallery asserted both flags after Apply. A new process loaded Studio, Arabic, Ocean, Dark, compact rows, collapsed navigation and both gradient options.

## Accessibility and direction

For the current Arabic window, the native accessibility tree exposed مرسى as an image, then separate buttons for the environment and طيّ الشريط الجانبي. On the actual macOS window an AXUIElement probe activated the AccessKit tree and queried it again after the initial update. The Arabic picker exposed a named AXRadioGroup with four named AXRadioButtons. المرفأ had keyboard focus. The English Studio row exposed separate AXCheckBox “Select atlas-api-1” and AXButton “Stop atlas-api-1”. The [pinned adapter](../../../third-party/gpui/accesskit_macos-0.27.3/src/node.rs) maps those roles. The first query only exposed native window chrome.

In both languages the product mark and transport controls keep their orientation. The sidebar, reading order and actions mirror. Image references and port pairs keep their technical order. The gallery exercises focus, cancel, control positions, command-palette return, dialog exclusion and the filter result. All four workspace tours and a relaunch using the saved Studio profile passed the ⌘B, ⌥⌘A, ⌥⌘S and Escape sequence. The design uses labels and glyphs alongside color and no continuous background animation. Token tests cover contrast, including custom settings. Full VoiceOver narration, increased-contrast and reduced-motion system overrides and all input methods still need human qualification. This review did not change system preferences.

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

The latest local package is `target/qualification/v3/current/review/index.html`. The earlier package remains at `target/qualification/v3/review/index.html`. It was rebuilt on this machine using the preserved historical revisions. Open it offline, compare releases side by side, switch locale or scene, and click either image to see its original resolution. The silent video is a scripted native session captured from the review PID's own window. Use the individual gallery frames for comparisons. Recording cadence depends on machine load. It uses GPUI keyboard dispatch and fixture actions, including injected search and selection. It is separate from the rendering benchmarks.

To reproduce the package, collect the historical galleries as `original-images`, `v1-images`, `v2-images`, and the current gallery as `v3-images` under one directory. Use the qualifying revision listed in [the measurements](performance.md). Add optional `pass1-images`, `pass2-images` and `pass3-images`. Save the 16 chrome-bearing windows in `windows` with names such as `harbor-ar-dark.png`. Record the isolated interactive executable with `MARSA_REVIEW_TOUR=1`, save `tour.mp4`, and capture `onboarding-native.png` and the relaunched window as `restored.png`. Run `python3 tests/bench/review-package.py target/qualification/v3` with Python, Node and FFmpeg available. The [generator](../../../tests/bench/review-package.py) validates PNG chunks, variant sets, JavaScript syntax and video decoding. Keep the full package local. Only scaled native evidence and sanitized measurements are versioned.

## Verification and next gate

The shared controls revision passed 110 library tests across the preview GUI, core, localization and UI crates, 100 component snapshots, 720 gallery cases and four extra switch captures. At 1340 px a click intended for Settings used to open Reports. The gallery now clicks Overview, Settings and Containers at both 1340 and 1440 px in both languages and themes. It also checks the native control placement update and the menu radius. On macOS, the Arabic style menu announced “الاستوديو. محدّد”. Applying Harbor saved the draft and relaunching showed Harbor.

The launch revision passed 109 preview library tests and 704 gallery cases with four additional switch captures. In native macOS previews with simulated services, all four workspaces showed motion followed by a static ray. The wordmark stayed fixed. Switching focus and toggling the sidebar after playback kept the ray still. In a short process sample, CPU use averaged 8.5% of one core for 2.5 seconds during playback and 0.036% for four seconds after settling. This sample includes all window activity. It does not measure GPU usage or battery impact.

The earlier page corner revision passed 104 preview library tests, the default GUI check, preview Clippy, formatting, asset checks and 704 gallery cases with four additional switch captures. The gallery samples the rendered page boundary for all 48 combinations of layout, corner size, language and appearance. It also clicks the preset buttons and verifies that Escape restores the previous draft. In a separate native Harbor session, the accessibility actions for Appearance, Layout, Soft and Apply saved `soft`. The page corner matched pixel for pixel after relaunch. Earlier timing samples cover a different implementation and do not qualify this revision.

In the earlier V3 review, the locked release desktop build, qualification executable, formatting, workspace check, both Clippy configurations, brand validation, preview library tests and workspace tests passed locally. A concurrent build first consumed an outdated compiled core. A later run lacked a port-owner result under load. The owner lookup has a one-second deadline. The isolated retry and full rerun passed without changing that check. Platform-dependent ignored tests remain outside this evidence.

The next decision belongs to the owner. Choose whether Harbor is the recommended starting point and which visual changes remain. Only after separate authorization should a later task qualify live service continuity, assistive technology, prolonged stability and the migration sequence in [the original review](../README.md#acceptance-and-migration-order). No default or production onboarding change is part of this review.
