# Matched measurements on Apple silicon

[Scope and status](README.md) · [Findings](findings.md) · [Reproduce](reproduction.md) · [Accelerated stress and timed protocol](endurance.md)

## Conditions and limits

Measured 24 December 2026 on one Mac15,11, Apple M3 Max (14 CPU and 30 GPU cores), 36 GiB, macOS 27.3.1 build 26C91, AC power, reported power mode 2. The built-in panel reported 1728 × 1117 logical points at 2× and up to 120 Hz. The external display reported 1920 × 1200 at 1× and 60 Hz. Frame budgets are 8.33 and 16.67 ms respectively. Actual refresh can vary. Release build, arm64, Rust 1.100.1, macOS deployment target 27.0, vendored gpui-pre 0.3.16 and gpui-component 1.1.0. Native hidden windows use 1440 × 900 at 2× unless specified. No real engine supplied this data.

The control is `9ef48bbab06c7a696232b7b816d03fb6b90bcd5e`. Product changes tested in the paired fixtures correspond to `96679a44` through `b48a2245` with the development probes. Later `7530cc9e` changes owner reconnection and `a09589b7` changes event processing. Neither path runs during service-free scrolling. The probe commit is `09b09a1c`. See [binary provenance](reproduction.md) for the distinct attempts. Do not interpret the cross-build series as a benchmark of a real connected daemon.

Three processes per build and layout/view, alternating control/candidate order between trials. Each opens 50,000 containers and as many images first, then 0, 1, 10, 100, 1,000, 5,000 and 10,000 in warm windows. Synthetic names and 20 projects follow the existing V3 generator. Each cell has 90 scroll draws at 50k and 30 at other sizes. Percentiles use nearest rank, medians of scalar actions use the middle trial. The machine remained in ordinary use. Initial load averages were 4.18/3.18/2.59. Compiles, snapshots, profiling, indexing and a hidden endurance process overlapped parts of the study. Load reached 23.39/15.23/12.36. No claim of statistical significance.

The separate single-pass matrix hit the unchanged 125 ms sampler limit during the final intrusive heap trial. A new stress suite completed. Three paired matrix attempts lost checkpoints under load, two in Tide Table and one in Harbor Table. Incomplete artifacts were preserved, then the same cells reran. Only complete runs enter the paired distributions. Completed slow frames and outliers stay included.

## 50k matrix

All timings in ms. Input is a programmatic scroll request through CPU draw. Readback is a separate synchronous GPU wait and pixel copy. Neither measures physical input to screen presentation. In a 90-frame cell P99 equals the observed maximum. See [control](results/before.csv), [candidate](results/after.csv) and [per-frame observations](results/frames-50k.csv).

| Layout and view | Control P95 | Candidate P50 | P95 | Difference | P99 / max | Input P95 | Readback P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Lagoon Table | 3.566 | 3.104 | 3.784 | +0.218 (+6.1%) | 4.150 | 3.787 | 9.045 |
| Lagoon Cards | 3.615 | 3.039 | 3.773 | +0.158 (+4.4%) | 4.311 | 3.776 | 9.908 |
| Studio Table | 3.726 | 2.935 | 3.753 | +0.027 (+0.7%) | 4.175 | 3.756 | 9.355 |
| Studio Cards | 3.844 | 3.047 | 3.696 | −0.148 (−3.9%) | 4.517 | 3.699 | 9.587 |
| Tide Table | 3.431 | 2.994 | 3.640 | +0.209 (+6.1%) | 4.297 | 3.644 | 8.469 |
| Tide Cards | 3.278 | 2.877 | 3.280 | +0.002 (+0.1%) | 3.502 | 3.283 | 8.634 |
| Harbor Table | 3.483 | 2.982 | 3.509 | +0.026 (+0.7%) | 4.685 | 3.510 | 9.285 |
| Harbor Cards | 3.744 | 2.938 | 3.322 | −0.422 (−11.3%) | 3.650 | 3.323 | 9.640 |

The draw target of 5 ms held in every cell. Lagoon Table had non-overlapping original per-process P95 ranges, so four additional alternating pairs repeated that cell. Control P95 values were 3.756, 3.999, 3.669 and 3.344 ms. Candidate values were 3.471, 3.581, 4.635 and 3.173 ms. The direction reversed and the ranges overlapped. Tide Table originally ranged from 3.147–3.520 and 3.089–4.230 ms respectively. No repeated projection was recorded during scrolling. The differences remain inconclusive.

### Actions and inventory

Medians across the eight 50k cell medians in ms. The benchmark directly edits some model properties and dispatches other commands. These are separate from physical typing, IME and asynchronous provider work.

| Action | Control | Candidate | Change |
|---|---:|---:|---:|
| First inventory index | 13.722 | 13.818 | +0.096 (+0.7%) |
| First projection | 12.247 | 12.281 | +0.034 (+0.3%) |
| Single selection | 3.462 | 3.526 | +0.064 (+1.8%) |
| Select all | 4.569 | 4.455 | −0.114 (−2.5%) |
| Search | 6.819 | 6.879 | +0.060 (+0.9%) |
| Running filter | 13.824 | 14.070 | +0.246 (+1.8%) |
| Sort | 16.083 | 15.774 | −0.309 (−1.9%) |
| Group | 17.317 | 17.627 | +0.310 (+1.8%) |
| Unfiltered workspace switch | 4.495 | 4.515 | +0.020 (+0.4%) |
| Unfiltered Table/Cards switch | 4.605 | 4.671 | +0.066 (+1.4%) |

Comparable action costs remain. Grouping exceeds a 60 Hz frame and several actions exceed a 120 Hz frame. Image tag comparison across 50k entries took a median 21.024 → 21.536 ms over five runs each. Full data changes still cost work. [The larger exploratory series](endurance.md) includes the 1,003 ms first open.

### Overview and Reports

Five alternating process pairs each forced 100 unchanged draws per monitoring setting, then pointer motion, bell, theme and resize work. Both sides used the same 50k inventory. The control has a counter at the original traversal. Printing it adds control overhead. Monitoring enabled here exercises the service-free render path, without a live sampling task.

| Monitoring | Full scans per 100 draws | Draw median ms | Draw P95 ms | Draw P99 ms | Worst ms |
|---|---:|---:|---:|---:|---:|
| Enabled | 100 → 0 | 1.781 → 0.719 | 2.441 → 0.812 | 2.674 → 0.956 | 3.016 → 1.122 |
| Disabled | 100 → 0 | 1.622 → 0.686 | 2.136 → 0.759 | 2.373 → 0.841 | 2.583 → 0.920 |

P95 fell by 1.629 ms (66.7%) and 1.377 ms (64.5%). The candidate traversed only at initial load and replacement. A real state change to 33,334 running rows took a median 16.245 → 15.049 ms (−1.196 ms, −7.4%) including projection and draw. The current probe validates both 1024 and 1440 widths and release. [Raw trials](results/redraw.csv) distinguish isolated draws and the full interaction interval. [Reports](visual-review.md) fell from 1,000 to 12 rows and from 7.390 to 0.598 ms repeat P95.

## Process lifetime and streams

[100 fresh processes per side](results/launches.csv), 10 containers, hidden, clean temporary profile, OS caches uncontrolled. Each run checked palette opening and dismissal, inspector opening and dismissal, weak release and normal exit. Time starts immediately before spawning. Opening includes native initialization, generated data, first snapshot and preferences. Dispatch is timed separately. Exit includes the entire run and polling granularity.

| Stage | Control P50 / P95 / P99 / max ms | Candidate P50 / P95 / P99 / max ms | Median difference |
|---|---|---|---:|
| Open | 369.3 / 943.9 / 1,315.6 / 2,423.5 | 328.8 / 369.3 / 456.6 / 478.2 | −40.5 (−11.0%) |
| First keyboard command | 9.99 / 12.56 / 13.72 / 16.23 | 8.99 / 11.52 / 12.29 / 12.54 | −1.00 (−10.0%) |
| First pointer command | 14.90 / 16.70 / 18.37 / 18.43 | 13.72 / 15.46 / 15.71 / 17.27 | −1.18 (−7.9%) |
| Spawn through exit | 454.2 / 1,053.7 / 1,409.2 / 2,528.7 | 404.4 / 498.5 / 566.2 / 589.6 | −49.8 (−11.0%) |

The process series was sequential per build. Warm caches and competing loads confound the change. In the interleaved 50k matrix, median spawn to first window was 428.3 → 422.3 ms. No reboot or genuinely OS-cold measurement. The 50 ms display latency target remains open.

In the [resource lifecycle probe](results/lifecycle.csv), 100 reopens gave P95 16.93 → 17.81 ms. Full open through release including readback and a 5 ms delay gave 35.36 → 38.20 ms, with a candidate maximum of 66.36 ms. Two further 100-cycle trials per side returned P95 35.20–36.37 → 34.95–35.94 ms. Every weak release succeeded. This probe exercises the container view. The [whole desktop run](endurance.md) measures a different workload.

Eight paced log cases per side included 1k, 10k, 50k and 100k lines/s with one and 32 sources. Median total delivery was 1,029.7 → 1,037.2 ms. At 100k and 32 sources, synchronous P95 was 2.067 → 1.973 ms. Delivery includes pacing, filtering and UI work. Default retention can evict lines silently. Scroll anchoring under sustained input and loss on a real provider remain open.

A separate optimized Rust replay extracted `activity_records` and its projection types from both revisions. Forty alternating parses per size used ascending JSON container start events, one per second with the sequence number as actor ID. Both sides asserted length 256 and the newest timestamp. At 10k records the [first bounded tree](results/events-initial.csv) raised median cost from 1.755 to 2.497 ms. Replacing it with a capped deque restored the chronological append path. [Final series](results/events.csv) measured 1.799 → 1.730 ms median (−0.069 ms, −3.9%) and 1.934 → 1.824 ms P95. At 256 records median was 68.5 → 67.0 µs. The robust gain is bounded retention. Disordered responses can require up to 256 positions of movement per insertion. Network and alert presentation are excluded.

## Resource budgets

The [PID sampler](../../../../tests/bench/platform/process.c) converts the process user and system times with mach timebase. CPU is 100 times CPU seconds divided by elapsed seconds, relative to one logical core. Energy is the difference in the kernel process estimate in nJ divided by elapsed seconds and 1,000,000. Interrupt wakeups omit other wake sources. Physical footprint is the process charge, RSS resident mappings and peak the lifetime high water of footprint. All memory figures use 2²⁰ bytes per MiB. These exclude any separate daemon, guest, WindowServer and uncharged allocations. The sampler, debugger and Swift helper are outside the child.

[Idle observations](results/idle.csv) use 6 s startup, status query, 2 s settling, 41 samples about 0.5 s apart, verified hide, then the same settled sampling interval. Each window has 10 sample resources except the stopped case. A single visibility reading cannot establish continuous focus or occlusion. A and B denote active and background at the first status query. Each arrow compares control and candidate.

| Fixture | Visible state | Visible CPU % | Hidden CPU % | Visible footprint MiB | Visible IRQ wakes/s | Visible mW estimate |
|---|---|---:|---:|---:|---:|---:|
| Harbor | B → A | 0.002 → 0.209 | 0.0020 → 0.0018 | 112.1 → 91.6 | 0.39 → 5.04 | 0.03 → 5.15 |
| Lagoon | A → B | 0.102 → 0.023 | 0.0027 → 0.0045 | 87.7 → 108.7 | 1.82 → 2.57 | 2.58 → 0.37 |
| Studio | A → B | 0.005 → 0.003 | 0.0028 → 0.0024 | 91.8 → 90.5 | 0.44 → 0.44 | 0.08 → 0.05 |
| Tide | A → A | 0.701 → 4.821 | 0.0027 → 0.0040 | 112.4 → 112.2 | 14.65 → 45.79 | 19.04 → 146.22 |
| Stopped Harbor | B → B | 0.001 → 0.003 | 0.0017 → 0.0016 | 84.2 → 83.6 | 0.34 → 0.44 | 0.03 → 0.03 |

Tide exceeded the 0.5% target. Its candidate first and second halves averaged 9.612% and 0.047%, with several bursts over 20% in half-second intervals. Three further alternating pairs returned 0.0018%, 0.0019%, 0.1791% on control and 0.0055%, 0.0043%, 0.8621% on candidate. The last pair started active and ended inactive. The others were inactive at both queries. These service-free windows cannot be polling a real guest. The intro plays at most one 3.4 s cycle after first activation. It cannot explain every late burst. No single cause was isolated. Continuous idle redraw and active-window CPU remain unqualified. Every verified hidden sample stayed below 0.1%. A later 63.67 s Tide window on `a09589b7` used 0.0033% CPU but was inactive at all 151 observations. The control used 0.2886% over 63.57 s with four active observations. Neither was hidden. See `tide-interval2.log` in the local output. AX minimization was unavailable. Its diagnostic rows represent a still-visible window. See [additional service-backed idle cases](engine-lifecycle.md) for stopped, empty, monitored, settings, menu, loss and retry. An unsupported stream and excessive retries were independently reproduced and corrected.

[Eight independent 50k first windows](results/settled-50k.csv) were held for 20 seconds without scrolling, pixel readback or presentation changes. The penultimate sample precedes teardown. Footprint was 184.6–187.5 MiB, RSS 206.1–208.9 MiB, peak footprint 385.0–394.5 MiB. The 200 MiB goal was met for settled footprint only in this hidden workload. The 100 MiB light target was missed by Lagoon, Tide and the stopped production-entry case. Active matrix median footprint per cell was 412.6–423.6 → 413.1–441.0 MiB. That includes selection, switches and synchronous pixel captures. It cannot be attributed solely to the inventory or GPU.

The independent 100 layout, 100 view and 200 mixed switch trials measured P95 draw 2.155 → 2.022, 1.750 → 1.928 and 3.044 → 3.211 ms. A separate intrusive vmmap pass showed settled footprint 97.5 → 97.6, 96.9 → 96.6 and 104.2 → 104.0 MiB. In the mixed candidate the initial footprint was 42.7 MiB. Allocated zone totals rose from 31.4 to 33.7 M and live allocations from 58,326 to 64,584. Corresponding control totals rose from 31.4 to 33.6 M and 58,175 to 63,378. Reported resident IOAccelerator mappings rose from 10.5 to 13.5 M on both, while IOSurface stayed at 20.1 M. These partial mappings cannot account for all footprint growth. The [stress investigation](endurance.md) details the separate 41.3 MiB increase across 203 releases. Both hidden Harbor probes also reported two leaked objects totalling 80 bytes. Restricted attachment prevented definitive attribution.

### Graphics and power

A five-second targeted Metal System Trace of the settled Harbor child exported zero target application command-buffer submissions and zero command-buffer error rows. The completion table contained 2,095 entries without attributable process IDs. This cannot prove zero GPU work. The optional whole-machine utilization gauge ranged from 0–34% on control and 0–35% on candidate during the matrix. No per-app power saving follows. Time Profiler, sample, footprint and vmmap produced local evidence. Allocations could not attach. Power Profiler explicitly reported macOS unsupported. No permission, code-signing, power or sleep setting changed. No input-to-photon or GPU efficiency claim is made.

## Mixed inventory

A temporary generator against the release libraries at `a09589b7` extended the standard matrix for a [mixed run](results/mixed.csv) to 50k each of containers, images, volumes and networks, with up to 1,000 project groups. It varied script, long names, tags, duplicates, missing metadata, health and lifecycle states. The measurements cover Containers and snapshot indexing. All 64 fixture cells completed. At 50k the 30-draw P95 values for Table / Cards in ms were Lagoon 4.809 / 4.162, Studio 3.992 / 3.674, Tide 4.533 / **5.269** and Harbor 3.716 / 4.277. The first mixed Lagoon Table launch took 1,606.558 ms.

Three additional alternating pairs for Tide Cards yielded 3.338, 3.867 and **5.010** ms with mixed input and 3.803, 3.401 and 3.482 ms with standard input. The mixed target was missed in two of four processes. The larger readback cost also varied. Further attribution is open. The generator and repeats are local in `mixed.py`, `mixed.rs` and `mixed-repeat.log` under the hardening output.

## Dedicated resource pages

The [native probe](../../../../crates/marsa-gui/src/desktop/review/hardening.rs) navigates Images, Volumes, Networks and Compose with one synthetic project per container. It supplies the same number of images, volumes and networks as containers, without attached mounts or networks. Separate unit tests cover duplicate mounts, bind exclusion, duplicate network aliases, query filtering, same-size replacements and detail selection. On the same 1440 × 900 Harbor English light fixture, ten forced redraws follow each first draw. The control is `b8a61ca2` with the added row counter and probe. It failed the 50-row bound after recording every page. We avoided running that eager implementation at 50k. The candidate is `6ddabcfb`. [Raw observations](results/resource-draws.csv) include every synchronous draw and programmatic scroll through draw in microseconds. These short comparisons use one process per size and build, overlapping other work.

| Page | 1k rows built before → after | 1k repeat median ms before → after | 50k first draw ms | 50k scroll P50 / P95 / max ms |
|---|---:|---:|---:|---:|
| Images | 16 → 16 | 1.958 → 2.043 | 71.515 | 2.864 / 3.132 / 3.310 |
| Volumes | 1,000 → 18 | 17.103 → 0.671 | 26.046 | 0.871 / 1.018 / 1.157 |
| Networks | 1,000 → 18 | 18.336 → 0.644 | 12.954 | 0.856 / 0.958 / 1.031 |
| Compose | 1,000 → 18 | 16.502 → 0.634 | 19.006 | 0.845 / 0.877 / 0.994 |

At 50k the viewport built at most 16 image rows or 18 rows for the other pages. Each 30-step scroll spans the list, checks the final displacement and includes the GPUI measurement row. P99 equals the observed maximum. The large first projection, especially Images, can exceed a frame. One follow-up per layout and language/theme combination at 1k saved four end-of-list screenshots. See `resource-full-screens/` in the local hardening output.
