# M6-17 native measurements

On 2026-12-23 the test host was a MacBook Pro, Apple M3 Max, 14 CPU cores, 30 GPU cores and 36 GiB unified memory. macOS 27.3.1 reported a 3456 × 2234 display at 2× and a maximum of 120 Hz. Rust 1.100.1, locked release profile, deployment target 27.0 and protoc 37.1. Native GPUI with Metal, separate processes and disposable home directories. No live engine or application wallpaper in the proposed build.

## Comparison

The untouched route was captured at `5030d865` before visual changes. For matched measurements the control at `6e47dc37` uses the old interface with qualification only. The candidate at `2b63eadc` adds design-preview. Both use the same measurement phases and Docker-shaped dataset. This measures the UI change on top of #168. It is separate from the [runtime qualification](../spikes/M4-29-apple-silicon.md).

Four runs per build in alternating pairs, English light, 1440 × 900 at 2×, 50,000 containers in 20 projects plus 50,000 images. Each run jumps 30 times in increments of 1,100 rows. Nearest-rank pooled quantiles over 120 samples per side, medians over four trials for one-shot phases. Milliseconds throughout. [Raw trials](results) include synchronous readback, PID samples and [actual capture dimensions](results/sizes.csv). The CSV records microseconds, with shell rows containing index, draw, input through draw and readback.

| Metric | Control | Proposal |
|---|---:|---:|
| First window setup through draw, including projection | 124.16 | 123.56 |
| Draw P50 / P95 / P99 | 3.00 / 3.57 / 3.95 | 2.93 / 3.84 / 4.07 |
| Range of per-run draw P95 | 3.26–3.94 | 3.15–4.07 |
| Scroll request through draw P95 | 3.57 | 3.84 |
| Synchronous texture readback P50 / P95 | 7.26 / 7.88 | 8.18 / 9.33 |
| Search / filter | 7.38 / 13.12 | 9.15 / 12.46 |
| Select one / entire inventory after filtering | 2.59 / 7.73 | 2.76 / 8.63 |
| Collapse / expand | 2.65 / 2.10 | 2.81 / 2.38 |
| Dark theme / Arabic | 2.70 / 11.89 | 2.99 / 13.07 |
| Open inspector with custom colours | unavailable | 9.62 |
| Resize request through next draw | 1.76 | 2.52 |

The candidate stayed below the preferred 5 ms steady P95 with overlapping trial ranges. Several transitions exceeded 8.33 ms. Search now preserves unhealthy counts for the entire project. The first candidate measured 9.81 ms search and 12.32 ms full selection. A reusable ASCII buffer reduced repeated allocations. Counting hidden selection and computing checkbox state in one pass removed a redundant traversal. Search and selection still cost more than control. Investigate an inventory-scoped project summary before adding persistent indexes. Changing the background is included in the inspector and theme phases. The resize request follows customization with the inspector present only in the candidate. These phases cannot isolate gradient cost or measure OS resize completion.

A separate stress run covered 100 window closes and the existing 100,000-line logs fixture. The fully selected table suite produced 248 frames at eight sizes, with a guard against steady-state selection rescans. The final selection changes passed the bulk suite again.

## Process measurements

The sampler uses the existing PID-scoped Mach counters. Active figures are medians of the last available samples at roughly 100 ms intervals. An active process can exit between polls. CPU and power use each trial's counter delta divided by the sampled interval. Values above 100% use more than one core. The idle series used ten services in a visible release window, two launches per side in ABBA order at the same size. The candidate was `916ff29f` before the search and selection optimization. Twenty-one samples at roughly 500 ms intervals began about two seconds after window detection.

| Measurement | Control | Proposal |
|---|---:|---:|
| Active RSS / footprint / sampled lifetime peak, MiB | 270 / 438 / 459 | 230 / 388 / 408 |
| Active CPU, wakeups/s and estimated W | 108.3% / 6.6 / 4.39 | 83.6% / 7.0 / 2.95 |
| Active threads / file descriptors | 7 / 7 | 5 / 7 |
| Launch to first detected window, ms | 708.5 | 624.8 |
| Idle RSS / footprint / lifetime peak, MiB | 157 / 145 / 352 | 111 / 108 / 308 |
| Idle CPU over entire sample / latter half | 0.56% / 0.010% | 1.10% / 0.025% |
| Idle wakeups/s / estimated mW | 8.0 / 5.1 | 13.9 / 12.4 |
| Idle median threads / file descriptors | 5.5 / 8 | 5.5 / 8 |
| Median host GPU utilization, active / idle | 0% / 21% | 0% / 15.5% |

The full short idle sample misses the 0.5% goal. Bursts clustered near launch. Both settled well below it during the second half. The 108 MiB figure is a sample with a ready fixture, so the stopped-engine target remains open. The GPU gauge covers the whole host. Energy counters are estimates. Do not attribute differences to the GPU or claim a lasting memory improvement from four short runs.

**Unknowns.** Cache-cold versus warm launch, first usable input, isolated projection duration, live engine recovery, device GPU time, real frame pacing, sustained 60/120 FPS, a stopped-engine process and long-run stability remain unqualified. A window-server poll includes detection overhead. A synchronous screenshot is a separate operation. Neither approximates a presented frame. Requested 1920 and 2560 widths both resolved to 1728 × 1010 on this display. The 960, 1024, 1280, 1440 and 1512 cases were distinct. Windows and Linux desktop visuals remain unverified.
