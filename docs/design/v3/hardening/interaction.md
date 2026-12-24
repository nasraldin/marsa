# M6-17 · Interaction and presentation

## Graphics and input

A separate release diagnostic checkout at `77e488a6` instrumented the same vendored Apple renderer. No renderer patch ships. The probe sent alternating Command-K and Escape key events into its own AppKit window after seven seconds. It logged the key timestamp, actual focus and occlusion, the rendered palette state, serial number, GPU start and end and [drawable presentation](https://developer.apple.com/documentation/metal/mtldrawable/addpresentedhandler(_:)). The common monotonic time base allows per-input correlation. Each sequence requested 40 keys spaced by at least 150 ms. The first Tide process ended after 38 keys. No missing events were synthesized.

For a visible input the result must show the corresponding open or closed state at a nonzero presentation time after dispatch and before the next key. GPU duration is the [command buffer interval](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpuendtime) on the GPU. Occupancy is the union of these intervals within the input window divided by its length. It quantifies actual renderer GPU execution duty during interaction. It cannot measure shader occupancy, total chip capacity, compositor cost or the electrical-to-photon interval. The injected events omit physical device and OS delivery latency.

| Layout, key window | Matched | Dispatch to present P50 / P95 ms | GPU command P95 ms | GPU duty |
|---|---:|---:|---:|---:|
| Harbor, yes | 40 | 33.20 / 38.99 | 1.28 | 5.69% |
| Harbor, yes, repeat | 40 | 34.73 / 40.39 | 1.22 | 5.74% |
| Studio, yes | 40 | 33.23 / 41.59 | 1.25 | 5.31% |
| Tide, yes | 40 | 33.25 / 38.72 | 1.07 | 5.17% |
| Studio, no | 40 | 30.89 / 41.00 | 1.13 | 1.60% |
| Lagoon, no | 40 | 32.64 / **54.76** | 1.17 | 1.40% |
| Lagoon, no, repeat | 40 | 31.91 / **53.05** | 1.19 | 1.43% |
| Lagoon, mixed (22 of 40 key) | 40 | 32.72 / 40.30 | 1.38 | 4.06% |
| Lagoon, no, fourth trial | 40 | 29.06 / 37.96 | 0.90 | 1.28% |
| Tide, no | 38 | 31.70 / **61.20** | 1.01 | 1.30% |

[All trials](results/presentation.csv) retain one occluded Harbor window with 40 state changes and no presented frames during the sequence. It has no latency percentile. Other trials also contain zero-time presentation callbacks. Their counts are reported independently. Frames with no timestamp cannot establish presentation. The available runs already exceed the proposed 50 ms P95 in some visible, unfocused windows. GPUI draw timings alone cannot close this finding.

## Logs, history and safety

- The old wrapped log used the tail length as its stable identifier. Appending ten lines four times while inspecting a 500-line tail left the same index over different content. The control's top sequence moved from 501 to 511, 521, 531 and 541 in all four language and appearance combinations. It also failed the initial requested-scroll position check. A second diagnostic removed that assertion only in the private driver to observe all four updates. The product code in that checkout remained untouched.
- The corrected fixture uses the same scroll request over 1,000 lines of mixed Arabic, English and ANSI content. The first anchored sequence is inside the expected history range. **All 16 append checks preserved it exactly**. Splicing the expired prefix rebases wrapped positions. Uniform and filtered lists adjust for discarded rows. Pausing freezes the snapshot. Following resumes at the tail. The anchor cannot retain a line which the bounded buffer has already discarded.
- The 8,000-line and 2 MiB limits remain. The footer now discloses local discards from the first retained sequence, including the test with 50 evictions. The bell, Overview and Activity disclose possible omissions when an event response reaches 256. Previously no such warning was visible. Upstream truncation below the cap and missing events during outages cannot be counted by the client.
- Disabled removal confirmation used muted foreground colors. The label now uses primary text while keeping the disabled control, explicit confirmation and submit guard. At 2×, the modal fill and solid glyph pixels measured **2.16 → 14.10** in light and **3.47 → 16.18** in dark in both languages. The analysis used the dominant fill and strongest repeated glyph color in the label crop, excluding the icon. These are rendered sRGB luminance ratios, with anti-aliased edges excluded. This verifies readability of this label only.
- The former generic action failure now asks the user to check engine connection and container state before retrying. A dismissible alert in each language and appearance fitted the native 1440 × 900 window. It does not guess a cause or suggest automatically repeating a destructive action.

Local captures include `resource-full/confirm-*`, `continuation/anchor/confirm-*`, `continuation/messages/failure-*`, `continuation/anchor-variants` and `continuation/drift-variants`. Associated logs include `pixels.log`, `drift-variants.log` and `anchor-variants.log`. The new native log assertion is in the [qualification fixture](../../../../crates/marsa-gui/src/screens/containers/qualification.rs).

## Tide, focus and idle CPU

The earlier 4.821% visible reading was dominated by the first half of the sample (9.612%, then 0.047%). That trace did not tag events. The target remains ≤0.5% visible and ≤0.1% hidden on one logical core. No global redraw throttle, focus suppression or brand animation change was made based on that one observation.

Two 132-second processes per layout requested activation, resignation of key status, deactivation, minimization and hiding at 26-second intervals. The host can change focus independently. The [state breakdown](results/idle-states.csv) uses observed state for each interval. The five digits after `s` encode app active, key window, app hidden, window minimized and window visible according to AppKit occlusion. The measurement aligns cumulative process samples with local event / mouse / root render counts, excludes the first seven seconds and four seconds after state changes, and reports both inclusive and event-free intervals. A monitor callback runs approximately once per second. Short slices are diagnostic only.

| Layout | Examples without events, visible | App hidden and fully occluded | Minimized |
|---|---|---|---|
| Tide | Key 0.316% / 8 s, background 0.135% / 48 s | 0.086% / 18 s and 0.085% / 7 s | 0.102% / 20 s and 0.097% / 19 s |
| Studio | Background 0.125% / 40 s | 0.042% / 3 s | 0.035% / 19 s and 0.096% / 20 s |
| Lagoon | Key 0.036% / 18 s, background 0.064% / 43 s | 0.035% / 13 s and 0.041% / 19 s | 0.038% / 20 s and 0.034% / 19 s |
| Harbor | Background 0.125% / 64 s | Hidden with visibility bit still set, 0.035% / 16 s and 0.079% / 18 s | 0.036% / 20 s and 0.043% / 20 s |

An app can report hidden before the visibility bit clears. In that state Studio measured 0.245% for ten event-free seconds and Tide 0.139% for six. Both exceeded the hidden goal. Harbor also reached 0.625% with mouse events. The hidden target cannot be certified from selective quiet samples.

### Attribution

- Tide recorded 60 root renders by 4.19 s on the first run, then no additional root draw through 16 s. One focused segment included 105 mouse events, two renders and 0.869% CPU over nine seconds. Removing event intervals left eight seconds at 0.316% and zero draws. A focused Studio segment including input and animation reached 4.150% with 91 renders in 11 seconds. This variation was not unique to Tide.
- The GPUI mouse dispatch path performs hit testing, listener dispatch and cursor resolution even without a root render. [Two controlled trials](results/pointer.csv) sent only application-local mouse events to the fixture, first at a fixed point, then across rows. The occluded trial moved from 0.126% to 1.814% with 527 fixed-position events in six seconds. In the visible background trial 533 events took 2.936%, 531 movements took 2.890%, and quiet intervals between and after were 0.200% and 0.252%. There were zero root renders in those bursts. The diagnostic timer and event injection contribute to these numbers.
- Window activation schedules focus and can start finite reveal and stepped Manta callbacks. The [ray](../../../../crates/marsa-ui/src/components/manta.rs) steps at the authored 85 ms cadence. No permanent Tide frame request was visible after settling. The service-free view excludes provider polling. The real stopped entry-point runs cover the owner subscriptions separately. There was no evidence of a persistent per-design timer behind the spike.
- The experiment reproduces input and focus-related bursts. It cannot retrospectively identify the exact events behind the original 4.821%. Sustained, input-free key-window coverage remains incomplete across layouts. Keep this finding open.

## 50k projection and keyboard access

Three matched Harbor Table pairs alternated order on the cohort-only build and the UI fix. The [per-process rows](results/reorder.csv) include the first snapshot index, first projection, creation of the full snapshot window, dispatch through draw for individual actions, and P95 of 30 GPUI scroll draws. Index precedes creation. Projection is included in creation. Timings are milliseconds.

| Median | Before | After |
|---|---:|---:|
| Inventory index | 14.44 | 14.47 |
| First projection | 12.67 | 11.11 |
| First window after indexing | 104.70 | 100.63 |
| Reverse sort | 14.53 | 5.76 |
| Group | 15.98 | 17.08 |
| Search | 6.34 | 6.72 |
| Filter | 12.91 | 14.31 |
| P95 scroll draw | 3.67 | 4.00 |

The [projection](../../../../crates/marsa-gui/src/screens/containers/list.rs) now reverses a run only when its membership and total ordering remain valid. Headings, environment boundaries, selection eligibility and card indices stay in place. A new filter, inventory, collapsed set or grouping can still force reconstruction. Grouping became slower in this small sample. The initial projection also still exceeds a 120 Hz frame interval. No improvement is claimed for these paths. The two versions differ in keyboard instrumentation before scrolling.

One additional full matrix per design verified Cards. P95 scroll draws were 3.32 ms Harbor, 3.33 Lagoon, 4.42 Studio and 3.30 Tide. All ten matrix processes covered 0, 1, 10, 100, 1,000, 5,000, 10,000 and 50,000 rows with eight releases each. These standard cases do not invalidate the prior [heterogeneous Tide misses](benchmarks.md#mixed-inventory).

The preview now anchors focus to the virtualized list while paging. Native assertions sent Page Down at 50k, checked positive offset, sent End and checked further movement, used Tab to enter a realized descendant and Home to restore offset zero and list focus. Unit coverage checks clamping and page context. The previous implementation lacked those bindings. This test does not certify complete focus order, screen reader announcements or every single row. The host reported VoiceOver and Increase Contrast disabled and the process lacked AX trust. No settings were changed. The instrumented child could minimize its own AppKit window, which enabled the idle measurements above.

## Customization and review scope

A separate qualification copy exercised 4 layouts × 3 background styles × 64 combinations of language, theme, density, table / cards, gradient softness and gradient reversal. Age, ports and sidebar flags varied with other bits. After each of **768** forced draws the driver verified the applied preference structure and pointer identity of the container inventory. This is a state and rendering check. It does not independently cross every flag, accent, pin, viewport, accessibility preference and project state or prove visual quality for all 768 combinations.

The supplementary local comparison in `continuation/review/index.html` links to the earlier package. It shows disabled confirmation and action failures side by side in four variants, plus log and monitoring captures and real engine outage, recovery and notification evidence. A headless local check decoded all 29 image placements at each of 388 and 1376 CSS pixels and verified that the page fit horizontally. The captures themselves come from native GPUI.

## Clean release controls

The release fixture at `4cbcdad6` repeated all four layouts without in-process event, memory or render probes. Each launched in a fresh home. Measurements started after eight seconds of settling, with twelve consecutive two-second intervals in each state and a further four-second delay after hiding. The [PID controls](results/settled-current.csv) use the entire interval for the mean CPU estimate. Activity and hide flags were checked at each boundary. The initial state means the app was shown. Other windows could obscure it.

| Layout | Active flag before / after | Shown mean CPU % | Median 2 s CPU % | Maximum 2 s CPU % | Hidden mean CPU % | Shown footprint MiB |
|---|---|---:|---:|---:|---:|---:|
| Tide | true / false | 0.9311 | 0.0142 | 3.7193 | 0.0052 | 111.3 |
| Lagoon | false / false | 0.0117 | 0.0038 | 0.0771 | 0.0024 | 88.2 |
| Studio | false / false | 0.0063 | 0.0026 | 0.028 | 0.0032 | 92.33 |
| Harbor | false / false | 0.0031 | 0.0016 | 0.0086 | 0.0037 | 112.92 |

Tide exceeded the visible limit while activation changed. Its median interval was well below the threshold. Retain the mean and the maximum. The visible idle target remains open. The same four hidden controls stayed below 0.1%. The event-instrumented and uninstrumented measurements have different overhead and visibility histories.
