# V2 · Native measurements

[Design comparison](README.md) · [Earlier baseline](../performance.md) · [Raw traces](results) · [Reproduction](../../../tests/bench/README.md#desktop-design-review)

## Method

On 2026-12-23, Apple M3 Max, 36 GiB, macOS 27.3.1, 2× Metal, Rust 1.100.1, locked release profile and deployment target 27.0. Compare the same opt-in native fixture at V1 `dd438d16` (executable code at `2b63eadc`) and V2 `4e962f3b`. Use the qualification and design-preview features for both. V1 ignores the design parameter. Each design has its own fresh V1 control. Keep the historical measurements of shipping layout versus V1 separate.

Run [compare-review.py](../../../tests/bench/compare-review.py) with the control executable, candidate executable, a new results directory and `--design studio`, repeating with lagoon and tide. Two ABBA sequences per comparison give four runs per side. Each uses an isolated process and directory, English light, 1440 × 900, 50,000 synthetic containers across 20 projects plus 50,000 images. Each run has 30 jumps of 1,100 rows. Pool 120 draws per side using nearest-rank P50, P95 and P99. Report the median of four samples for each single transition. CSV units are microseconds. Shell rows contain jump index, draw, request through draw, and synchronous Metal readback. These are CPU-side timings and snapshot costs. Display presentation, dropped frames and live Docker latency remain unknown.

## Original desktop to Studio

A separate [direct comparison](results/original) pairs the retained qualification-only build at `6e47dc37` with V2 Studio at `4e962f3b`, using the same ABBA method. Both binaries ran again for this comparison. The control shows the original layout with the isolated harness on the #168 foundation. This avoids estimating the cumulative change from two different sets of V1 results. The different control layouts also change the number of visible rows. The two Studio samples illustrate run-to-run variation.

| Original desktop → Studio | Original | V2 Studio |
|---|---:|---:|
| Draw P50 / P95 / P99, ms | 2.797 / 3.324 / 3.480 | 2.572 / 2.972 / 3.209 |
| Range of individual P95, ms | 3.262–3.388 | 2.704–3.209 |
| First window setup / readback P95, ms | 116.677 / 8.158 | 116.742 / 8.958 |
| Search / filter, ms | 7.319 / 12.058 | 8.367 / 12.302 |
| Select all / switch language, ms | 7.500 / 11.206 | 7.771 / 12.495 |
| Active CPU / wakeups per second | 105.751% / 7.7 | 80.732% / 7.0 |
| RSS / physical footprint / peak footprint, MiB | 279.02 / 438.76 / 459.13 | 224.74 / 386.58 / 407.16 |

Studio drew faster and used less sampled physical memory than the original in this series. Search cost an additional 1.048 ms. The control lacks the new Appearance panel, so the customisation and subsequent resize phases have different work. Compare those against V1 below.

## V1 to V2 in milliseconds

| Runs | V1 draw P50 / P95 / P99 | V2 draw P50 / P95 / P99 | V1 → V2 search | V1 → V2 filter |
|---|---|---|---|---|
| [A · Lagoon](results/lagoon) | 2.704 / 3.214 / 3.385 | 2.571 / 2.896 / 3.016 | 8.215 → 8.647 | 11.915 → 12.170 |
| [B · Studio](results/studio) | 2.617 / 2.971 / 3.210 | 2.646 / 3.160 / 3.247 | 8.445 → 8.668 | 11.509 → 12.470 |
| [C · Tide](results/tide) | 2.656 / 3.094 / 3.214 | 2.536 / 2.879 / 2.995 | 8.517 → 8.587 | 11.779 → 11.912 |

Studio's pooled P95 rose 0.189 ms (6.4%). Per-run P95 ranges overlap at 2.921–3.099 and 2.842–3.247. Lagoon and Tide drew faster in these runs. All three stayed below the preferred 5 ms steady draw threshold. Single transitions including language, search, filtering and the inspector can exceed 8.33 ms. Four paired trials cannot establish statistical significance.

| Studio transition, in execution order | V1 | V2 |
|---|---:|---:|
| First window setup through draw | 111.597 | 114.094 |
| Scroll request through draw P95 | 2.973 | 3.162 |
| Synchronous readback P95 | 8.834 | 8.771 |
| Collapse / expand | 2.457 / 2.095 | 3.277 / 2.224 |
| Switch to dark / switch to Arabic | 2.620 / 11.985 | 3.125 / 12.986 |
| Search / filter in Arabic dark | 8.445 / 11.509 | 8.668 / 12.470 |
| Select one / all | 2.641 / 7.976 | 2.662 / 7.837 |
| Open Appearance with custom colours | 8.515 | 9.178 |
| Resize request through draw | 2.129 | 2.281 |

Lagoon starts with icons and Tide changes horizontal labels. Treat collapse as design-specific. The resize timer stops before macOS finishes resizing. Before eliminating repeated health decoding at `ea7d7548`, Studio measured 9.605 ms search and 13.267 ms filter. Summing per-project counters recovered part of the cost. The before-optimisation trials are local. Search and filtering still merit profiling before migration.

### Final inspector recheck

After stabilising the two gradient button widths, we [repeated the Studio comparison](results/editor) with the same V1 control and the final editor build. Pooled draw P95 was 3.530 → 3.469 ms. The individual P95 ranges overlapped (3.160–3.781 and 2.858–3.756). The median customisation phase was 9.017 → 9.771 ms, search 8.711 → 9.112 ms and filter 12.636 → 13.111 ms. The steady draw difference changed direction between series. The editor and filtering overhead remained. Keep both samples when interpreting the results.

## CPU, memory and energy

Sample process counters approximately every 100 ms during the active benchmark. For rates, use the difference between last and first counters divided by their actual time interval, then the median across runs. CPU is relative to one core. Memory figures use the last sampled values including the footprint high-water mark. These short runs include startup.

| Active Studio | V1 | V2 |
|---|---:|---:|
| Process duration, ms | 771.0 | 783.2 |
| CPU | 80.329% | 83.571% |
| RSS / physical footprint / peak footprint, MiB | 227.18 / 386.34 / 406.98 | 228.17 / 386.70 / 407.28 |
| Threads / file descriptors | 5 / 7 | 5 / 7 |
| Wakeups per second | 6.1 | 6.2 |
| Estimated power, mW | 3069.8 | 3132.2 |
| Host GPU median | 12% | 7% |

The host GPU counter includes other applications. Power is a process counter estimate. Neither establishes a GPU or battery saving. In two short interactive idle runs per side (ten services, 21 samples each), CPU rose from 0.556% to 0.995% and wakeups from 9.7 to 17.9 per second. A second alternating series with 41 samples per run over 21.4–21.8 seconds showed the opposite. V1 used 0.159% and 0.065% CPU with 5.25 and 1.45 wakeups/s. Studio used 0.045% and 0.046% with 1.25 and 1.19 wakeups/s. Idle impact is inconclusive. Raw interactive files use the idle and long-idle prefixes in the Studio folder.

## Additional probes

In separate temporary source copies, instrument generation, the first projection, process spawn, first draw and a verified ⌘K palette open. Repaint a stationary viewport 15 times per background after a warm-up draw. [Timing files](results/timing) record microseconds. Initial and interactive are epoch values relative to spawn. Report first observed launch separately, then median of the following three warm launches. No cache flush was performed. These results include fixture startup. The keyboard delta includes focus and a draw.

| Instrumented Studio · ms | V1 | V2 |
|---|---:|---:|
| First observed process to draw | 1410.625 | 1132.133 |
| Warm process to draw | 363.866 | 347.977 |
| Warm process to palette | 372.705 | 358.062 |
| Palette delta, four-run median | 9.380 | 9.173 |
| First projection, four-run median | 11.247 | 11.881 |
| Gradient / tint / solid, median of run medians | 1.561 / 1.551 / 1.539 | 1.514 / 1.498 / 1.506 |

The gradient difference within V2 is 0.008 ms versus solid in this probe. Order and noise limit interpretation. The [bulk suite](results/bulk.csv) guarded against steady selection rescans over 248 frames across eight cases. The [resource suite](results/frames.csv) includes 100 close and reopen cycles and a 100,000-line logs fixture. They exercise components separately from the full shell. The gallery's CoreAnalytics diagnostic remains unresolved. Recheck process lifetime, search costs, physical displays and sustained workloads before any production decision.
