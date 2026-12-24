# M6-17 native performance review

These measurements and linked captures document an earlier V3 build. See the [current gallery](README.md#same-data-same-task) for navigation and brand placement.

**Review result.** Harbor drew the 50,000-container table in 4.496 ms at P95 against 4.447 ms for its paired V2 Studio control. Search improved from 11.195 to 8.002 ms and full selection from 11.154 to 4.715 ms. The independent matrix met the preferred 5 ms draw P95 in 62 of 64 cases. Both misses were Studio Cards. The longest mixed sequence preserved the filtered selection through 200 changes and settled at 82.72 MiB. Ready Harbor missed the idle CPU target in two of three launches. Broad filtering, reordering and first language changes remain expensive.

[Matched trials](#matched-table-comparisons) · [All workspaces and views](#v3-workload-matrix) · [Switching](#live-switches-and-resource-lifetime) · [Idle](#visible-idle-windows) · [Method and limits](#reproduction-and-limits)

On 2026-12-23 we measured a MacBook Pro (MacBookPro18,2) with an Apple M1 Max, 10 CPU cores, 32 GPU cores, 64 GiB of unified memory and a 5120 × 2880 main display. macOS 27.3.1 (26C91), Xcode 27.3, Rust 1.100.1, protoc 37.1 and the locked release profile target macOS 27.0. The Mac was on AC power. A separate temporary home and private socket path isolate each launch. The fixtures use native GPUI with Metal, bundled IBM Plex and synthetic Docker summaries. No daemon, VM or live Docker subscription participates.

The [V1](../performance.md) and [V2](../v2/performance.md) reports describe another computer. All timings below come from this Mac. The [V2 checkpoint](https://github.com/nasraldin/marsa/commit/e0bf3bd89b48fd6eca7ac841589d2ae093461d08) includes the gradient control correction.

Release fixture sizes were 72,635,824 bytes for the original, 73,057,184 for V1, 73,067,536 for V2 and 73,515,088 for V3. The 447,552-byte V3 increase over V2 (0.61%) includes the measurement code and other preview changes. It cannot isolate Harbor's code size. The separately built production GUI without preview was 70,480,656 bytes.

## Before editing

Three unmodified release launches per design, 1440 × 900 logical pixels at 2×, English light, 50,000 containers across 20 Compose projects plus 50,000 images. Each launch jumps through 30 positions in 1,100-row steps. Timing columns use milliseconds. Draw percentiles use nearest rank across 90 samples for each design. Other timings are per-launch medians. [Timings](results/baseline.csv) and [PID counters](results/baseline.jsonl) preserve all trials.

| V2 | Window through configured draw | Draw P50 / P95 / P99 | Search / filter | Select one / all | Theme / language | Appearance / resize request |
|---|---:|---:|---:|---:|---:|---:|
| Lagoon | 141.078 | 3.760 / 4.495 / 4.901 | 10.713 / 15.598 | 3.884 / 10.711 | 2.958 / 15.365 | 11.303 / 3.261 |
| Studio | 166.755 | 3.956 / 4.524 / 5.384 | 11.413 / 17.349 | 3.981 / 10.000 | 4.232 / 17.436 | 12.582 / 3.354 |
| Tide | 140.096 | 3.865 / 4.443 / 4.603 | 11.584 / 16.839 | 4.194 / 11.306 | 3.784 / 15.567 | 12.406 / 3.649 |

The first observed Studio window took 813.630 ms. No cache purge or OS-cold protocol was used. V2 Studio in a separate visible window with ten services used 0.209% of a core over 41 PID samples spanning 20.53 s, starting three seconds after launch. CPU fell to 0.008% over the second half. The final physical footprint was 84.31 MiB, RSS 110.83 MiB, with five threads and eight file descriptors. The first sampled 0.52 s alone consumed 18.11 ms of CPU time and 23 interrupt wakeups. Sampling this launch for a shorter interval would give a different answer.

## What each run measures

The [matched harness](../../../tests/bench/compare-review.py) keeps its measurement order. GPUI 0.3.16 [draws during window creation](../../../third-party/gpui/gpui-pre-0.3.16/src/app.rs). The harness applies a second fixture snapshot for the requested comparison, so its first-window measurement includes another projection. Search and filtering follow switches to dark and Arabic. “All” selects the entire local inventory including hidden rows. The search and filter probes update view state directly, without measuring keyboard or IME delay. The resize timer stops at the next synchronous draw, before any asynchronous resize completion. Scroll-to-draw includes dispatch. Texture readback is measured independently. These values cannot establish presentation rate or dropped frames.

The [V3 matrix](../../../tests/bench/v3.py) uses a [separate native path](../../../crates/marsa-gui/src/desktop/review/v3.rs). Each style and presentation gets a new process per trial. It applies the requested options before GPUI's first draw. The 50,000 case runs first to isolate process startup and memory. Opening the command palette with ⌘K, verifying the open state and dismissing with Escape exercises a real first command. The remaining 0, 1, 10, 100, 1,000, 5,000 and 10,000 cases each open a fresh window in that process. One and ten use the [service sample](../../../crates/marsa-gui/tests/native_desktop.rs) with ports and health. Larger cases use numbered workers with a corresponding image per container. They have 20 projects, with one exited worker per three containers. The driver checks that the Desktop and ContainerView weak handles expire and the window list clears on each close.

- The 50,000 case uses 30 timed jumps. Others use ten. Jumps use the current renderer's visual row count. Small collections can fit in the viewport, so these measure stationary refresh cost. No resource operation is timed against an empty inventory.
- Three backgrounds use ten stationary draws apiece after one warm-up. The driver changes presentation and workspace, returning to the starting choice after each switch. It then changes columns, density and navigation. Subsequent actions compare first and repeat theme and language changes, reverse the sort, switch to flat grouping, open and close Inspect, search, filter, select, change view, change workspace and request a narrower window. A column preference may have no visible effect in Cards. These timings depend on the preceding state and differ from the historical harness.
- In separate processes, 100 workspace transitions cycle Lagoon → Studio → Tide → Harbor → Lagoon, 100 presentation transitions alternate Table and Cards, and 200 combined changes vary layout, presentation, theme, language, density, sidebar labels and Inspect. Each process keeps one window throughout its sequence. Three selected Atlas rows are hidden by an observatory search and unhealthy filter. Every switch asserts context, presentation, inventory map identity and the identities of five child entities. The combined sequence opens Inspect for two steps in every ten.
- Checkpoints sample one PID at steps 0, 10, 25, 50, 75 and 100, with a second cycle for 200 changes. The final sample follows three seconds of settling. The counters come from the existing [macOS process sampler](../../../tests/bench/platform/process.c). CPU is relative to one core. Memory uses MiB. Wakeups are cumulative interrupts. The energy counter is an estimate. The optional GPU percentage covers the whole machine. The separate heap pass pauses only the child for `vmmap -summary` and retains malloc zone totals along with graphics and surface mappings. Its timing is excluded.
- The fixture checks the Desktop service, startup, refresh and store task slots and the ContainerView service, stream, operation and search subscription state. A pre-existing one-shot connection delay belongs to ContainerView. The recorded timer flag indicates whether it still awaits completion. GPUI has no public process-wide count for every live entity, subscriber, task or timer in this build. Five GPUI creation observers installed by the test count Desktop, ContainerView, ResourcesView, SystemView and Environment. The fixture requires one creation of each type for the entire run, including setup. These observers, identity and release checks, and tracked slots give scoped evidence only. A service-free test cannot establish behaviour with live streams or an actual stopped engine.

## Matched table comparisons

Every adjacent pair below has its own control. Each pair uses two ABBA sequences, four launches per side and 120 pooled scroll draws per side. Timings are milliseconds. Percentiles use nearest rank, other values are trial medians. The [timings](results/matched.csv) and [samples](results/matched.jsonl) preserve the separate trials. Compilers ran separately. Other processes and the host GPU load varied.

The original layout uses the qualification-only GUI at `6e47dc37` with the shared V1 build foundation. V1 uses `dd438d16` with design preview. Both ignore the layout argument. Each is paired with a fresh V2 Studio run. Studio is also the closest V2 control for Harbor because both show navigation labels and lifecycle tabs. Lagoon, Studio and Tide each use their own V2 design as a control. Row counts in the viewport can change with the workspace.

Studio's P95 was 0.437 ms lower than the original and 0.476 ms lower than V1. Trial ranges overlapped in both pairs. Search was 1.354 ms slower than the original and 0.348 ms slower than V1. The filter difference changed sign between controls. The original lacks the appearance editor and the subsequent resize has different content. Lagoon can already be collapsed on entry. The editor and navigation timings should be interpreted with those differences in mind.

PID samples use 100 ms sleeps plus sampler overhead. CPU, wakeup and energy rates use cumulative deltas over the actual first-to-last sample interval. Each thread, descriptor, RSS and footprint figure uses the last sample with positive values for all four, preserving any exit samples with zero footprint or unavailable thread and descriptor counts in the archive. Peak is the last sampled lifetime high-water mark. A process can exit between observations. The short active runs include startup. Four of 48 matched launches ended during a PID sample. Their final RSS, footprint and handle figures use the preceding live sample.

| Pair member | Window | Draw P50 / P95 / P99 | Trial P95 range | Scroll / readback P95 |
| --- | ---: | ---: | ---: | ---: |
| A · Original | 152.760 | 4.240 / 4.867 / 5.543 | 4.545–5.543 | 4.872 / 12.233 |
| A · V2 Studio | 145.163 | 3.908 / 4.430 / 4.996 | 4.126–4.996 | 4.432 / 11.331 |
| B · V1 | 169.117 | 4.247 / 4.838 / 5.610 | 4.283–5.610 | 4.844 / 12.292 |
| B · V2 Studio | 143.520 | 3.814 / 4.362 / 4.632 | 4.132–4.632 | 4.365 / 10.830 |
| C · V2 Lagoon | 157.149 | 4.103 / 4.710 / 4.867 | 4.432–4.867 | 4.714 / 12.476 |
| C · V3 Lagoon | 148.384 | 3.850 / 4.595 / 4.703 | 4.010–4.691 | 4.598 / 12.001 |
| D · V2 Studio | 145.148 | 3.818 / 4.428 / 4.746 | 4.049–4.633 | 4.432 / 12.907 |
| D · V3 Studio | 140.054 | 3.784 / 4.298 / 4.366 | 4.015–4.366 | 4.301 / 11.309 |
| E · V2 Tide | 137.006 | 3.793 / 4.652 / 5.419 | 3.855–5.419 | 4.657 / 11.784 |
| E · V3 Tide | 150.161 | 3.829 / 4.574 / 5.038 | 3.812–5.038 | 4.579 / 12.162 |
| F · V2 Studio | 142.351 | 3.869 / 4.447 / 4.873 | 4.166–4.803 | 4.451 / 12.297 |
| F · V3 Harbor | 144.317 | 3.795 / 4.496 / 4.958 | 4.093–4.958 | 4.500 / 11.810 |

| Pair member | Search / filter | One / all | Dark / Arabic | Collapse / expand | Appearance / resize request |
| --- | ---: | ---: | ---: | ---: | ---: |
| A · Original | 10.123 / 16.032 | 3.851 / 10.590 | 4.119 / 16.352 | 3.635 / 3.245 | — / 2.448 |
| A · V2 Studio | 11.477 / 16.945 | 4.344 / 11.180 | 4.188 / 17.780 | 4.868 / 3.308 | 13.285 / 3.492 |
| B · V1 | 10.817 / 16.991 | 4.561 / 11.614 | 4.429 / 19.373 | 4.014 / 3.502 | 13.591 / 3.775 |
| B · V2 Studio | 11.165 / 16.407 | 3.801 / 10.194 | 4.454 / 16.968 | 4.569 / 3.213 | 11.904 / 3.424 |
| C · V2 Lagoon | 11.178 / 16.361 | 4.441 / 10.207 | 3.790 / 17.834 | 3.266 / 4.672 | 12.520 / 3.409 |
| C · V3 Lagoon | 7.886 / 15.031 | 3.764 / 4.885 | 3.490 / 15.864 | 3.212 / 4.635 | 12.241 / 3.601 |
| D · V2 Studio | 10.914 / 15.989 | 4.010 / 10.304 | 4.405 / 17.558 | 4.425 / 3.133 | 12.404 / 3.282 |
| D · V3 Studio | 8.232 / 15.628 | 4.062 / 5.094 | 4.199 / 17.058 | 4.364 / 2.732 | 12.397 / 3.536 |
| E · V2 Tide | 11.226 / 16.511 | 4.218 / 11.032 | 3.788 / 16.234 | 4.287 / 3.224 | 13.049 / 3.591 |
| E · V3 Tide | 8.053 / 16.034 | 4.376 / 5.107 | 3.639 / 15.256 | 4.044 / 2.873 | 12.384 / 3.422 |
| F · V2 Studio | 11.195 / 16.880 | 4.126 / 11.154 | 4.064 / 17.348 | 4.625 / 3.132 | 12.912 / 3.747 |
| F · V3 Harbor | 8.002 / 15.566 | 3.995 / 4.715 | 4.308 / 17.569 | 4.431 / 3.187 | 11.890 / 3.511 |

| Pair member | Sampled s | Core % / wakeups per s | Footprint / RSS / peak MiB | Threads / FDs | mW / host GPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| A · Original | 0.945 | 109.46 / 3.89 | 246.8 / 278.5 / 266.3 | 7.0 / 7.0 | 3256.7 / 24.0 |
| A · V2 Studio | 0.949 | 84.21 / 4.22 | 193.6 / 223.4 / 214.1 | 5.0 / 7.0 | 2282.2 / 22.0 |
| B · V1 | 1.014 | 82.85 / 4.14 | 194.2 / 228.9 / 215.4 | 5.0 / 7.0 | 2101.5 / 23.5 |
| B · V2 Studio | 0.946 | 84.77 / 4.58 | 199.9 / 237.0 / 214.1 | 5.5 / 7.0 | 2340.0 / 20.0 |
| C · V2 Lagoon | 0.935 | 80.95 / 5.16 | 195.0 / 231.5 / 215.1 | 5.0 / 7.0 | 2111.3 / 19.2 |
| C · V3 Lagoon | 0.917 | 84.53 / 4.66 | 187.1 / 224.0 / 213.6 | 5.0 / 7.0 | 2309.8 / 15.0 |
| D · V2 Studio | 0.921 | 80.65 / 4.00 | 198.2 / 235.2 / 214.5 | 5.0 / 7.0 | 2111.2 / 28.0 |
| D · V3 Studio | 0.923 | 83.89 / 5.21 | 197.0 / 230.0 / 213.6 | 5.0 / 7.0 | 2274.3 / 19.2 |
| E · V2 Tide | 0.883 | 83.15 / 4.65 | 197.0 / 233.6 / 213.8 | 5.0 / 7.0 | 2235.9 / 14.0 |
| E · V3 Tide | 0.924 | 81.75 / 5.22 | 194.6 / 231.6 / 214.0 | 5.0 / 7.0 | 2165.6 / 37.0 |
| F · V2 Studio | 0.924 | 82.98 / 4.49 | 194.3 / 230.7 / 214.5 | 5.0 / 7.0 | 2187.6 / 27.8 |
| F · V3 Harbor | 0.921 | 84.68 / 4.36 | 197.1 / 234.1 / 214.1 | 5.0 / 7.0 | 2303.0 / 16.8 |

**What changed against V2.** In the four pairs C–F the search median fell by 2.682–3.292 ms and selecting the full inventory fell by 5.210–6.439 ms. Filtering improved by 0.361–1.330 ms. Individual selection and resize changes were mixed. Refined Studio and Tide took 0.052 and 0.158 ms longer to select one item. Lagoon and Studio took 0.192 and 0.254 ms longer on the resize request. Tide's median setup rose 13.155 ms. Harbor's setup, dark and Arabic transitions rose 1.966, 0.244 and 0.221 ms relative to Studio.

All four pooled table P95 values were below 5 ms. Each pair's individual trial ranges overlapped. Harbor's P95 was 0.049 ms higher than Studio's. One Tide trial reached 5.038 ms. Harbor's active footprint and RSS were 2.8 and 3.4 MiB higher, while sampled peak was 0.4 MiB lower. Active CPU and estimated power increased in Lagoon, Studio and Harbor, and fell in Tide. Host GPU medians in pair E were 14% and 37%, illustrating other machine activity. Treat the small differences as provisional. Those short paired runs do not establish a sustained CPU, GPU or battery change.

## V3 workload matrix

Three launches per layout and presentation, with the order reversed on the middle pass. Each of [64 cases](results/matrix.csv) has three windows. The [raw event series](results/windows.csv) contains 2,400 scrolling or stationary frames. The smaller cases each pool 30 frames, the largest each pool 90. Every case recorded exactly one projection through the last scroll. Each window released before the next was created.

The ranges below are across the eight combinations at each size. Index is store snapshot installation. Projection is the first ordered set of visible IDs, including project health, measured inside the window interval. The final column counts cells whose pooled P95 was below 5 ms. Results are in milliseconds.

| Count | Index | Projection | Window | ⌘K | Draw P95 | P95 < 5 ms of 8 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0.012–0.015 | 0.002–0.003 | 14.879–19.267 | 3.380–4.304 | 0.916–1.095 | 8 |
| 1 | 0.013–0.017 | 0.005–0.007 | 14.494–28.299 | 4.042–5.385 | 1.399–1.634 | 8 |
| 10 | 0.016–0.021 | 0.010–0.012 | 20.638–29.378 | 7.875–10.013 | 2.772–3.475 | 8 |
| 100 | 0.044–0.058 | 0.032–0.046 | 16.259–23.412 | 7.756–10.150 | 3.555–4.387 | 8 |
| 1,000 | 0.269–0.296 | 0.186–0.210 | 16.310–23.055 | 7.941–10.800 | 3.680–4.673 | 8 |
| 5,000 | 1.189–1.397 | 0.995–1.126 | 16.930–20.288 | 7.764–9.847 | 3.976–5.058 | 7 |
| 10,000 | 2.266–2.586 | 2.102–2.415 | 17.251–23.489 | 7.756–11.530 | 3.823–4.936 | 8 |
| 50,000 | 15.406–17.028 | 14.343–15.221 | 111.301–122.588 | 9.240–11.160 | 4.196–5.087 | 7 |

### Launch and drawing at 50,000

Spawn to draw includes process startup, embedded assets, synthetic data generation, indexing and window setup. The index timer precedes the window timer. The projection timer is inside it. ⌘K is the additional command interval through the first palette draw. Startup interrupts and physical footprint were sampled after Escape, before scrolling.

| 50,000 | Spawn to draw | Trial range | Window / index / projection | ⌘K | Initial wakeups | Initial MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Lagoon Table | 426.435 | 394.874–433.489 | 112.849 / 15.406 / 15.134 | 9.720 | 4 | 136.1 |
| Lagoon Cards | 415.893 | 412.196–417.015 | 111.301 / 16.564 / 14.379 | 10.940 | 3 | 136.7 |
| Studio Table | 419.267 | 407.910–466.072 | 117.666 / 16.669 / 15.008 | 9.240 | 3 | 135.9 |
| Studio Cards | 441.052 | 415.423–448.665 | 119.256 / 16.696 / 14.343 | 10.694 | 3 | 137.4 |
| Tide Table | 439.611 | 414.197–448.269 | 122.588 / 17.028 / 14.988 | 10.883 | 4 | 136.5 |
| Tide Cards | 436.326 | 408.124–460.912 | 118.455 / 15.639 / 14.939 | 11.160 | 3 | 136.3 |
| Harbor Table | 432.175 | 424.906–452.796 | 119.887 / 16.783 / 14.934 | 10.592 | 3 | 136.1 |
| Harbor Cards | 433.166 | 423.834–446.362 | 120.558 / 16.975 / 15.221 | 9.914 | 3 | 136.1 |

Draw percentiles use scrolling or stationary refreshes. Each background entry is a median of three trial medians at a fixed scroll position. Gradient, solid and tint ran in a fixed order. Their spread varies by layout, with no evidence of a consistent gradient penalty in this sample.

| 50,000 | Draw P50 / P95 / P99 | Trial P95 range | Scroll / readback P95 | Gradient / tint / solid |
| --- | ---: | ---: | ---: | ---: |
| Lagoon Table | 3.741 / 4.552 / 5.703 | 4.255–4.602 | 4.556 / 11.514 | 2.020 / 2.030 / 2.022 |
| Lagoon Cards | 3.762 / 4.368 / 5.193 | 4.305–4.806 | 4.372 / 11.361 | 2.370 / 2.385 / 2.257 |
| Studio Table | 3.663 / 4.581 / 5.864 | 4.570–4.723 | 4.584 / 10.974 | 2.279 / 2.520 / 2.635 |
| Studio Cards | 4.211 / 5.087 / 5.294 | 4.801–5.161 | 5.091 / 11.313 | 2.471 / 2.392 / 2.591 |
| Tide Table | 3.806 / 4.529 / 5.108 | 4.168–4.584 | 4.533 / 12.165 | 1.853 / 2.231 / 1.777 |
| Tide Cards | 3.836 / 4.723 / 5.435 | 4.049–4.753 | 4.727 / 12.526 | 2.647 / 1.824 / 2.388 |
| Harbor Table | 3.839 / 4.374 / 5.380 | 4.293–4.811 | 4.377 / 12.938 | 2.167 / 2.250 / 2.078 |
| Harbor Cards | 3.577 / 4.196 / 4.881 | 3.894–4.300 | 4.200 / 11.257 | 2.180 / 2.107 / 2.116 |

**62 of 64 cases met the preferred P95 below 5 ms.** Studio Cards missed at 5,000 (5.058 ms, trial range 4.123–5.293) and 50,000 (5.087 ms, 4.801–5.161). The [Studio grid](captures/studio-cards-ar-light.jpg) starts higher than Harbor’s and shows the edge of another row. [GPUI](../../../third-party/gpui/gpui-pre-0.3.16/src/elements/uniform_list.rs) rounds up a partially visible row. At three columns this can require constructing three more cards. Studio also uses raised cards in light appearance. These are plausible costs to isolate in a future profile. The timings do not establish their individual effects. No extra sorting or filtering occurred during scrolling.

### Operations at 50,000

| 50,000 | Sort / flatten | Search / filter | One / all | Inspect / return | Resize request |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lagoon Table | 18.607 / 20.261 | 8.253 / 16.450 | 4.724 / 5.884 | 4.712 / 4.345 | 3.273 |
| Lagoon Cards | 18.984 / 21.019 | 8.585 / 16.523 | 4.038 / 5.157 | 4.590 / 4.574 | 3.193 |
| Studio Table | 22.290 / 24.949 | 8.775 / 20.295 | 5.591 / 6.440 | 4.676 / 5.194 | 3.518 |
| Studio Cards | 18.516 / 20.780 | 8.029 / 16.075 | 4.211 / 5.061 | 5.020 / 4.542 | 3.222 |
| Tide Table | 18.519 / 19.855 | 8.226 / 15.847 | 4.658 / 6.081 | 5.321 / 4.585 | 2.945 |
| Tide Cards | 20.536 / 25.362 | 8.780 / 20.012 | 4.044 / 5.525 | 5.313 / 4.981 | 3.678 |
| Harbor Table | 18.831 / 20.514 | 8.636 / 17.469 | 4.829 / 6.070 | 5.034 / 4.546 | 3.217 |
| Harbor Cards | 18.984 / 20.838 | 8.179 / 17.117 | 4.080 / 5.021 | 5.128 / 4.345 | 3.062 |

Across the 24 large-window trials, reversing the grouped sort took a median 18.848 ms, with 13.395 ms in projection. Flattening took 20.748 ms, with 14.619 ms in projection. Search and Running took 8.369 and 16.655 ms. Their projection medians were 3.321 and 11.529 ms. The expensive broad predicate and sort phases remain synchronous. Inspect and return took 4.897 and 4.560 ms, with no new projection. Building the selection and applying the change took 1.534 ms of the 5.537 ms total for selecting all.

Layout moves Lagoon to Studio and the other three styles to Lagoon. View toggles the starting presentation. Unfiltered switches each return to their starting state. The later selected switches occur in compact Arabic dark with a Running filter, all local rows selected and the presentation changed before the layout.

| 50,000 | Layout / view | Selected layout / view | Column / density / nav | Dark / repeat | Arabic / repeat |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lagoon Table | 5.414 / 5.658 | 5.001 / 6.777 | 2.266 / 3.107 / 3.008 | 9.683 / 3.560 | 16.225 / 4.328 |
| Lagoon Cards | 5.270 / 5.880 | 5.182 / 6.298 | 2.330 / 3.312 / 2.950 | 9.704 / 4.155 | 16.882 / 4.735 |
| Studio Table | 5.531 / 6.945 | 7.143 / 8.073 | 2.591 / 3.723 / 3.270 | 8.180 / 3.982 | 14.224 / 5.477 |
| Studio Cards | 5.770 / 5.800 | 6.723 / 6.171 | 2.743 / 3.975 / 2.998 | 8.759 / 3.762 | 14.233 / 4.733 |
| Tide Table | 5.583 / 5.289 | 5.839 / 7.421 | 2.261 / 2.967 / 2.471 | 7.823 / 3.510 | 14.884 / 4.287 |
| Tide Cards | 5.712 / 6.321 | 6.169 / 6.626 | 2.174 / 3.702 / 3.133 | 10.338 / 4.154 | 15.938 / 5.192 |
| Harbor Table | 5.142 / 5.589 | 4.695 / 7.077 | 2.368 / 3.228 / 3.296 | 8.716 / 3.683 | 14.812 / 4.825 |
| Harbor Cards | 5.168 / 5.561 | 4.774 / 6.193 | 2.384 / 3.354 / 2.967 | 9.339 / 3.719 | 15.650 / 4.257 |

The first dark and Arabic actions took medians of 9.235 and 15.521 ms across the 24 large windows. State application took 0.095 and 0.054 ms. Repeats took 3.864 and 4.734 ms through draw. These controls are useful for diagnosing repeated work. Their prior states and content differ from the matched table runs.

### Active process at 50,000

Each [process record](results/windows.jsonl) has counters after the first command and after the operations above. The second sample supplies memory and counts. Rates include the initial 125 ms sampling pause, 30 texture readbacks, stationary repaints and transitions. The two host GPU samples per trial offer limited evidence.

| 50,000 | Footprint / RSS / peak MiB | CPU % / wakeups per s | Threads / FDs | mW / host GPU % |
| --- | ---: | ---: | ---: | ---: |
| Lagoon Table | 207.2 / 225.5 / 228.3 | 84.2 / 30.1 | 6.0 / 7.0 | 2220.3 / 27.5 |
| Lagoon Cards | 204.7 / 223.1 / 227.1 | 84.0 / 28.8 | 5.0 / 7.0 | 2186.7 / 23.0 |
| Studio Table | 206.7 / 225.0 / 228.5 | 85.0 / 27.8 | 6.0 / 7.0 | 2136.1 / 18.5 |
| Studio Cards | 204.7 / 223.0 / 228.7 | 83.8 / 30.4 | 5.0 / 7.0 | 2238.8 / 23.0 |
| Tide Table | 206.0 / 224.3 / 228.2 | 84.3 / 30.5 | 5.0 / 7.0 | 2148.7 / 19.0 |
| Tide Cards | 204.7 / 223.0 / 227.0 | 83.6 / 32.7 | 5.0 / 7.0 | 2052.8 / 26.5 |
| Harbor Table | 205.8 / 224.2 / 228.1 | 84.3 / 30.4 | 6.0 / 7.0 | 2205.6 / 36.5 |
| Harbor Cards | 203.8 / 222.1 / 226.5 | 84.2 / 29.1 | 6.0 / 7.0 | 2275.8 / 29.5 |

## Live switches and resource lifetime

One [timed sequence](results/switches.csv) per workload and one separate paused `vmmap` run per workload. The [latency summary](results/stress.csv) uses only the uninterrupted cases. CPU and wakeups span the initial through last active checkpoint, including readbacks and sampling pauses. They exclude the settling period. Each timed transition applies preferences, refreshes, draws and reads a Metal snapshot. These are in-place changes in the render path. They exclude selector navigation and disk persistence.

All 400 timed transitions and the separate 400 transitions in the allocation runs kept the same workspace entities and maps. After the diagnosis was set, the projection count was zero throughout each sequence, including 20 returns from Inspect in each combined run. The [Harbor](captures/switch-en-light.jpg) and [Studio](captures/switched-en-light.jpg) captures show the equivalent unhealthy filter, one Prometheus result, the project total of two running out of three and all three selected rows hidden. The stress fixture additionally asserts the exact query and selection IDs.

| Phase | Changes | Draw P50 / P95 / P99 | Request P50 / P95 | Readback P95 | CPU % / wakeups per s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Layout | 100 | 1.884 / 2.324 / 2.474 | 1.890 / 2.332 | 10.671 | 56.1 / 63.0 |
| View | 100 | 2.151 / 2.706 / 2.799 | 2.158 / 2.714 | 11.929 | 56.5 / 58.4 |
| Combined | 200 | 2.107 / 3.409 / 9.367 | 2.142 / 3.418 | 11.597 | 56.0 / 56.2 |

The largest combined draw took 16.264 ms on step 7, the first Arabic transition. The first dark transition at step 5 took 10.320 ms. Step 10 took 9.367 ms while returning from Inspect and switching theme. Several changes coincide on each of those steps. The difference between request and draw was approximately 0.066, 0.105 and 0.123 ms respectively. Most of the measured latency was inside GPUI drawing.

The memory columns below combine two separate sequences at equivalent checkpoints. Footprint, RSS, thread count, file descriptors, presence of the one-shot connection timer and cumulative wakeups are from the timed run. Malloc zone totals and the two resident graphics mapping classes are from the paused rerun, in `vmmap` units. They are partial views of unified memory, may overlap, and must not be added to the process footprint. Per-device Metal allocation totals and per-process GPU busy percentages were unavailable. The [raw samples](results/switches.jsonl) also include region counts.

Step 0 precedes the first texture readback. Lifetime footprint peaks were 128.19 MiB for workspace changes, 128.42 MiB for presentation changes and 131.38 MiB for combined changes. Both 100-step workloads reached approximately 108 MiB by step 10. Combined footprint stayed within 0.1 MiB of 110.7 MiB from step 75 to 200, then fell to 82.7 MiB after settling. The persistent increase relative to step 0 includes render resources. The difference between steady and settled samples is consistent with temporary buffers being reclaimed. These short sequences do not rule out slower retention. The [CoreAnalytics investigation](coreanalytics.md) treats window creation separately from these in-place changes.

| Checkpoint | Footprint / RSS MiB | Threads / FDs / timer | Wakeups | Malloc count / live / resident | IOAccelerator / IOSurface |
| --- | ---: | ---: | ---: | ---: | ---: |
| Layout 0 | 26.52 / 79.83 | 5 / 7 / 1 | 4 | 54807 / 15.9M / 21.1M | 10.2M / 20.1M |
| Layout 10 | 107.52 / 124.56 | 7 / 7 / 1 | 33 | 54560 / 15.8M / 21.4M | 10.2M / 20.1M |
| Layout 25 | 107.52 / 124.58 | 7 / 7 / 1 | 50 | 54972 / 15.8M / 21.4M | 10.2M / 20.1M |
| Layout 50 | 107.49 / 124.61 | 7 / 7 / 1 | 76 | 54665 / 15.8M / 21.4M | 10.2M / 20.1M |
| Layout 75 | 107.50 / 124.62 | 7 / 7 / 1 | 102 | 55152 / 15.9M / 21.4M | 10.2M / 20.1M |
| Layout 100 | 107.50 / 124.62 | 7 / 7 / 1 | 128 | 55064 / 15.9M / 21.4M | 10.2M / 20.1M |
| Layout settled | 79.47 / 103.98 | 7 / 7 / 0 | 142 | 55046 / 15.9M / 21.4M | 7984K / 20.1M |
| View 0 | 26.74 / 80.06 | 5 / 7 / 1 | 4 | 54756 / 15.9M / 21.4M | 10.2M / 20.1M |
| View 10 | 107.77 / 124.64 | 6 / 7 / 1 | 33 | 54774 / 15.9M / 21.7M | 10.2M / 20.1M |
| View 25 | 107.77 / 124.66 | 6 / 7 / 1 | 49 | 54925 / 15.9M / 21.7M | 10.2M / 20.1M |
| View 50 | 107.77 / 124.66 | 6 / 7 / 1 | 74 | 54921 / 15.9M / 21.7M | 10.2M / 20.1M |
| View 75 | 107.77 / 124.66 | 6 / 7 / 1 | 99 | 55072 / 15.9M / 21.7M | 10.2M / 20.1M |
| View 100 | 107.77 / 124.66 | 6 / 7 / 1 | 124 | 55042 / 15.9M / 21.7M | 10.2M / 20.1M |
| View settled | 79.70 / 103.98 | 5 / 7 / 0 | 132 | 55001 / 15.9M / 21.7M | 7984K / 20.1M |
| Combined 0 | 26.34 / 79.66 | 5 / 7 / 1 | 3 | 54758 / 15.9M / 22.3M | 10.2M / 20.1M |
| Combined 10 | 109.95 / 127.23 | 5 / 7 / 1 | 31 | 58989 / 17.4M / 23.6M | 11.2M / 20.1M |
| Combined 25 | 110.52 / 128.00 | 5 / 7 / 1 | 47 | 60417 / 18.0M / 24.2M | 11.2M / 20.1M |
| Combined 50 | 110.64 / 128.16 | 5 / 7 / 1 | 73 | 60101 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 75 | 110.72 / 128.23 | 5 / 7 / 1 | 99 | 60662 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 100 | 110.70 / 128.23 | 5 / 7 / 1 | 124 | 60654 / 18.1M / 24.3M | 11.2M / 20.1M |
| Combined 110 | 110.72 / 128.23 | 5 / 7 / 1 | 136 | 60202 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 125 | 110.72 / 128.25 | 5 / 7 / 1 | 153 | 60580 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 150 | 110.74 / 128.25 | 5 / 7 / 0 | 180 | 60178 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 175 | 110.72 / 128.25 | 5 / 7 / 0 | 205 | 60836 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined 200 | 110.72 / 128.25 | 5 / 7 / 0 | 230 | 60398 / 18.0M / 24.3M | 11.2M / 20.1M |
| Combined settled | 82.72 / 107.64 | 5 / 7 / 0 | 239 | 60391 / 18.0M / 24.3M | 9040K / 20.1M |

The allocation rerun showed 15.8–15.9M live in the two simple sequences. The combined workload rose from 15.9M to 18.0M by step 25. It held between 18.0M and 18.1M thereafter, with 24.3M resident from step 50. Graphics mappings rose by about 1M by the first combined checkpoint and fell on settling. Threads and file descriptors did not grow with each switch. This pattern is consistent with initial allocation and reuse. Individual allocations can still turn over within a stable total.

## Independent window and selection tests

The separate [bulk fixture](results/bulk.csv) used a 1120 × 720 logical window. It checked eight cases and 248 frames. After one warm-up per case, every frame drew 14 rows and passed the no-rescan assertion on the selected table. For 50,000 selected containers, 30 draws had P50 / P95 / P99 of 3.195 / 3.806 / 3.861 ms. The [PID series](results/bulk.jsonl) is separate from full-shell measurements.

The [component lifecycle suite](results/lifecycle.csv) exercised 1,405 frames and 100 close and reopen cycles. Each cycle checked window removal and expiry of the weak ContainerView handle. Median and P95 cycle times were 33.969 and 41.419 ms including setup, frame, readback, close and a 5 ms grace period. Eight synthetic log delivery tests covered 1,000 through 100,000 lines with one or 32 sources. The 100,000-line deliveries finished in 1.018 and 1.051 s, including the paced producer. Every return from logs cleared the tracked stream tasks. [Process samples](results/lifecycle.jsonl) cover all phases. These checks exercise component lifetime and bounded delivery separately from workspace changes.

A further three [unpaired Harbor launches](results/followup.csv) after the lifecycle suite used the historical table harness. The pooled 90 draws measured 3.748 / 4.521 / 6.168 ms at P50 / P95 / P99. Individual P95 ranged from 4.117 to 5.405 ms. Search, filtering and full selection took 8.152, 15.364 and 4.820 ms. [PID counters](results/followup.jsonl) are separate from the paired comparisons and the matrix.

## Visible idle windows

One visible English light window per case, 1440 × 900, ten services while ready and no containers in the stopped Harbor fixture. Sampling began three seconds after launch with 0.5 s sleeps. Late means the second half, samples 21 through 41. [V3 PID samples](results/idle.jsonl) and the separate [earlier V2 launch](results/baseline.jsonl) show cumulative counters. The V2 launch was recorded before editing, outside the later series.

| Window | Samples | s | Core % full / late | Wakeups per s full / late | Footprint / RSS / peak MiB | Threads / FDs | mW |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| V2 Studio | 41 | 20.53 | 0.209 / 0.008 | 3.21 / 0.39 | 84.3 / 110.8 / 107.1 | 5 / 8 | 1.45 |
| V3 Harbor | 41 | 20.50 | 1.152 / 0.005 | 11.12 / 0.58 | 85.3 / 112.3 / 107.5 | 5 / 8 | 10.88 |
| V3 Lagoon | 41 | 20.61 | 0.013 / 0.002 | 0.58 / 0.39 | 77.2 / 108.3 / 85.1 | 6 / 8 | 0.03 |
| V3 Harbor stopped | 41 | 20.60 | 0.011 / 0.005 | 0.58 / 0.39 | 73.5 / 102.6 / 81.5 | 6 / 8 | 0.02 |
| V3 Studio | 41 | 20.57 | 0.014 / 0.003 | 0.54 / 0.39 | 78.3 / 109.4 / 86.2 | 6 / 8 | 0.02 |
| V3 Tide | 41 | 20.58 | 0.454 / 0.005 | 3.50 / 0.49 | 84.4 / 111.4 / 102.9 | 6 / 8 | 4.16 |

At the first sample the ready V3 processes had already recorded 60–96 interrupt wakeups and the stopped fixture had 65. The original V2 Studio launch had 148. This initial burst is outside the rates in the table. The synthetic stopped Harbor footprint was 73.55 MiB, below the preferred 120 MiB in this service-free case. It does not measure the production GUI connected to a stopped daemon.

**Harbor missed the 0.5% CPU target over the full first sample interval.** Five consecutive intervals from 3.59 to 6.15 s into sampling accounted for 207.25 ms of CPU time and 176 interrupt wakeups. Tide used 90.23 ms and 58 wakeups in two adjacent intervals ending at 5.14 s. These bursts occurred after the three-second connection grace period. In this first series CPU in the later half was at most 0.005% for all V3 cases. PID counters do not identify the initiating events, and background activity was uncontrolled.

### Idle recheck

Because the first Harbor sample missed the target, we repeated the same visible protocol in [three fresh processes](results/repeat-idle.jsonl) after the release build and gallery ended. They ran in the order shown. All earlier results remain separate.

| Window | Samples | s | Core % full / late | Wakeups per s full / late | Footprint / RSS / peak MiB | Threads / FDs | mW |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| V3 Harbor | 41 | 20.60 | 0.012 / 0.003 | 0.53 / 0.39 | 79.2 / 110.2 / 87.1 | 6 / 8 | 0.01 |
| V2 Studio | 41 | 20.60 | 0.041 / 0.003 | 1.26 / 0.39 | 81.4 / 108.1 / 100.1 | 6 / 8 | 0.59 |
| V3 Harbor | 41 | 20.48 | 0.646 / 0.949 | 6.25 / 8.42 | 84.7 / 111.7 / 108.0 | 6 / 8 | 8.35 |

Harbor exceeded 0.5% over two of three complete intervals and one of three later halves. In the last run, CPU time rose by 91.59 ms and wakeups by 77 between 13.33 and 14.86 s of sampling, while threads briefly rose from six to eleven. This late event rules out a startup-only explanation. The active workspace has no continuous background animation or per-style update loop. The source of the intermittent bursts remains open. Repeat with a controlled foreground window, an input activity trace and a concurrent CPU profile before drawing conclusions about steady idle cost.

## Where work occurs

- The [shell](../../../crates/marsa-gui/src/desktop/mod.rs) owns the environment, routes and screen entities. [Preference resolution](../../../crates/marsa-gui/src/screens/workspace.rs) supplies the active policy to the page. The style selector replaces the normal body with miniatures. Inactive layouts have descriptors and a bounded set of overrides. There is no per-style timer, inventory, stream or window in these paths.
- The [list projection](../../../crates/marsa-gui/src/screens/containers/list.rs) holds one local project census for the exact immutable map. Its weak map identity rejects a replacement snapshot. Project counts precede predicates. Typing or filtering still scans candidates and orders the matches, but avoids a separate health decode for reconstructing project totals. External inventories keep their own endpoint boundaries. In the 50,000 case `worker-20` matches 1,111 names, while Running matches 33,333 rows. The matrix uses a flat sort for these actions and the paired runs use grouped ordering.
- The [card index](../../../crates/marsa-gui/src/screens/containers/list/grid.rs) records skipped headings. A column change maps a viewport anchor with binary search. The same ordered IDs support both renderers. Sorting compares borrowed summaries directly, then materializes the new order. Inspect previously cleared it. A preliminary trace counted a rebuild on every return from detail, 20 times in 200 combined switches. The [detail path](../../../crates/marsa-gui/src/screens/containers/mod.rs) now retains the order until a relevant change such as inventory publication, endpoint change or leaving Containers. This avoids holding a second order.
- The selected set is intersected with replacement inventory. When every local ID is selected, the visible count also determines how many are hidden. This saves a membership pass. Building the set, determining action eligibility and validating commands still cost work. Partial selection continues to check membership. The bulk command includes selected items hidden by filters.
- [Language changes](../../../crates/marsa-ui/src/direction.rs) update direction and component translations. [Appearance changes](../../../crates/marsa-gui/src/desktop/appearance.rs) resolve the palette and component settings. The shell compares palette, locale and display before publishing them. The action logs split state application from the ensuing draw. A fast state update can still require an expensive first layout of Arabic text. These aggregate timings cannot distinguish shaping, rasterization and caching individually.
- [GPUI snapshot readback](../../../third-party/gpui/gpui-pre-apple-0.3.16/src/metal_renderer.rs) creates a new shared BGRA8 texture, waits for completion and copies pixels. A 2,880 × 1,800 target holds 19.78 MiB of unpadded color data. These transient buffers affect measured peaks. The ordinary desktop does not call this test path to paint its background.
- GPUI appends key bindings. Repeated review windows now check the existing palette binding before registration. Matrix launches assert exactly one such binding after each open. Seven retained subscriptions on Desktop cover appearance, environment, context selection, system changes, search and two screen event channels. A separate observer on the resources page also follows the entity lifetime. ContainerView keeps the environment observer and, after setup, one search subscription. The creation guards add five test observers only during stress. These counts come from the code and scoped assertions.
- The connection grace period formerly requested a redraw after three seconds even when a ready or stopped snapshot had already arrived. In the preview the timer still completes. Its [pending state check](../../../crates/marsa-gui/src/screens/containers/states.rs) limits notification to a real loading transition. This removes one unnecessary invalidation. PID counters alone cannot attribute every startup wakeup to a specific caller.

## Reproduction and limits

Use the [native setup](../../../tests/bench/README.md#desktop-design-review) on Apple silicon. Keep each release executable separate. Build the original GUI with `qualification` only, all other checkpoints with `qualification,design-preview`. In the example, `q` contains executables named `original`, `v1`, `v2` and `v3`. Output directories must be new.

```sh
export MACOSX_DEPLOYMENT_TARGET=27.0
export PYTHONDONTWRITEBYTECODE=1
q=target/qualification/v3
for control in original v1
do
    python3 tests/bench/compare-review.py "$q/$control" "$q/v2" "$q/matched/$control" --design studio
done
for style in lagoon studio tide
do
    python3 tests/bench/compare-review.py "$q/v2" "$q/v3" "$q/matched/$style" --design "$style"
done
python3 tests/bench/compare-review.py "$q/v2" "$q/v3" "$q/matched/harbor" --design harbor --before-design studio
python3 tests/bench/v3.py "$q/v3" "$q/final-matrix" --trials 3 --heap
python3 tests/bench/measure.py "$q/v3" v3-bulk --bulk
python3 tests/bench/measure.py "$q/v3" v3-lifecycle
```

For idle, launch the executable in a fresh temporary home with a private socket path in `DOCKER_HOST`, `MARSA_CAPTURE_DIR` set to that directory, `MARSA_REVIEW=interactive`, `MARSA_REVIEW_LARGE=1`, `MARSA_REVIEW_VARIANT=en-light` and the desired `MARSA_REVIEW_DESIGN`. Sample only the child PID with [measure.py](../../../tests/bench/measure.py). Set `MARSA_REVIEW_STOPPED=1` for an empty stopped fixture in V3.

The matrix and stress summary tables report milliseconds. The long-form CSVs report microseconds. Each full-shell row starts with the case and event. Lifecycle and bulk rows start with the event, then the case or size. Their frame rows also end with the row count. Frame, shell and switch fields are step, draw, request through draw and readback. Action rows store the name and total, then the state-application interval when available. Matrix first rows give the window interval followed by time since process spawn. Relative times replace absolute launch times. Checkpoint JSONL stores elapsed milliseconds, bytes, cumulative CPU nanoseconds, energy nanojoules, interrupt wakeups and counts. A `heap-` prefix identifies intrusive runs. Graphics and malloc measurements keep the units printed by `vmmap`.

No temperature or display-refresh controls were imposed. The fixtures cannot establish a production GPU budget, end-to-end Docker latency, live subscription behaviour, pressure under sustained churn or 72-hour stability. The [long-run protocol](../../../tests/bench/README.md#72-hour-protocol) remains separate.
