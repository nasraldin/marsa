# M4-29 Apple silicon engineering report

**2026-12-23 · PR #168 · macOS arm64 · VZ**
The measured release builds support continued container qualification. They do not establish sustained 120 Hz presentation, a 72-hour stability result or release readiness. Independent VM hosting remains deferred under D-042.

[Run instructions](../../tests/bench/README.md) · [Raw measurements](../../tests/bench/results/2026-12-23-m3-max) · [Packaged tests](../../tests/bench/results/2026-12-23-m3-max/packaged-runtime.txt) · [Four-variant captures](../../tests/bench/results/2026-12-23-m3-max/variants)

## Host, artifacts and method

- Apple M3 Max MacBook Pro, 14 CPU cores, 30 GPU cores, Metal 4, 36 GiB unified memory, AC power, nominal 8,333 µs display interval. macOS 27.3.1 (26C91), Xcode 27.3 (27C47), Apple clang 23.1.5, Rust 1.100.1, protoc 37.1, Go 1.27.5. Deployment target 27.0. No host power or network changes.
- The starting PR head was `4330b18`, including main `22cce6c`. [Before](../../tests/bench/results/2026-12-23-m3-max/before.csv) uses unchanged product code with the `c6a9537` fixture. The visible harness explicitly activated its window and recorded display state after the first foreground attempt failed to resize. [Intermediate](../../tests/bench/results/2026-12-23-m3-max/after.csv) includes the container ordering, exact update IDs, selection and log batch changes. [Final](../../tests/bench/results/2026-12-23-m3-max/final.csv) includes wrapped virtualization and the remote digest index from `7f31e9e`. The four-variant capture mode was added after timing. The intermediate binary was a working tree build. A subsequent external-only invalidation fix leaves the measured local workloads unchanged.
- Three runs per build. The order was baseline, intermediate, intermediate, baseline, baseline, intermediate, then three final runs. These are short matched workloads on one machine. There is no confidence claim or 30-pair release comparison. Each screen has one warm-up and 30 scroll requests per run. The reported draw percentiles use 90 observations per inventory case. Update comparisons discard iteration zero. Reopen includes all 100 windows per run. Raw data retains the slow cases.
- The synthetic test feeds genuine client inventory summaries, not 50,000 live containers. Each record has two image tags. Containers span 20 Compose projects with running and stopped states. Each fixture uses actual GPUI views, 1,120 × 720 logical pixels at 2×, Marsa assets and reduced motion. Source inspection covered the pinned GPUI 0.3.16 Mac window, display link, list and snapshot paths, gpui-component 1.1.0 scrollbar support and active SDK process accounting headers. No dependency version changed. The native test uses the existing locked serde_json for Docker-shaped responses.
- Synchronous draw includes GPUI layout and paint preparation. Snapshot texture readback is separate. Input starts at a programmatic scroll request. Neither includes a physical mouse, event queue or display scan-out. The visible trial is a separate native window. Measurements of the full GUI executable and the Docker VM are separate again.

### Integration with Manta

The paired timings and [original captures](../../tests/bench/results/2026-12-23-m3-max/variants) predate the merge of `e09c37e` from main. The release fixture now applies the product default accent. The [Coral captures](../../tests/bench/results/2026-12-23-m3-max/variants-coral) cover the container and image tables, selections, image list and mixed-script wrapped logs in English and Arabic with each appearance. The full native and bulk runs completed after integration, including 100 reopen cycles. These checks ran alongside builds and are excluded from the timing comparison. Manta keeps its published decision number D-041. The container-first decision moved to D-042 and the desktop proposal to D-043.

## Findings and fixes

| Finding | Cause | Change and regression coverage |
|---|---|---|
| A 16-row viewport repeatedly processed 50,000 containers | Each draw grouped and sorted the inventory, copied every visible ID and collected project keys | Cache a single ordering and group list. Invalidate on relevant state, environment, filters, ordering, grouping and navigation. Iterate IDs at selection time. The native fixture checks sort, search, collapse, mode, filter and context changes |
| Scrolling with all containers selected still revisited the inventory | Each draw copied every selected ID, checked visible membership and tested bulk actions | Share the selection and cache its summary within the current ordering. The native regression counted 120 row visits for 100 containers and 20 groups before the change and requires zero on repeat draws. It checks action eligibility with filters, partial selection and clearing |
| The container Remove control appeared blank in all four variants | Both toolbar and row menu requested a missing trash-2.svg glyph | Reuse the packaged trash.svg from Images. The native asset check failed before the change. Both controls keep the same confirmation paths |
| External action replies could leave the new cached ordering stale | Create and lifecycle replies can replace the workspace directly outside the settings observer | Bind external orderings to weak workspace identity. The native regression failed before the fix and checks both shared and sole ownership during a direct update |
| Update badges could include fresh or pinned consumers of a moved tag, or carry results across engines | The drill-down used tag membership and retained registry output when the environment changed | Compare exact per-engine container IDs, clear results on environment or managed epoch and image changes, keep local tag checks. A red native environment-switch assertion and a shared-tag client regression cover these paths |
| Managed update checks duplicated both inventories. Remote digest lookup could scan all images per row | Both maps were copied to vectors and matching traversed the inputs multiple times | Borrow summaries. Compute identities and references together. Index full image IDs when remote results exist and preserve prefix fallback. A 1,000-consumer test counts two image visits for one full ID. A shortened ID still matches |
| Selecting all images made scrolling expensive | Every draw counted the entire selection and copied destructive confirmation inputs | Cache visible membership using weak row and selection identities. Materialize the exact removal targets on click and ignore a retired selection. Keep the existing confirmation dialog. Tests change both the selected keys and the displayed subset |
| A single fast log source drained well after the producer finished | The 512-line limit could not fit 1,600 short lines per 16 ms | Allow 2,048 records, keep the 128 KiB payload budget and include timestamp accounting. Preserve the deadline, two queued batches, 64 producer slots, ordered delivery and cancellation. Test capacity, 100,000 ordered lines, retained bytes and full-scan search agreement |
| Switching to wrapped logs caused a reproducible slow draw | The bounded tail still constructed and shaped up to 500 variable-height lines at once | Retain the 500-line tail and use GPUI ListState with estimated heights, actual measurement and a scrollbar. Check rollover, match navigation bounds, rendered row counts and mixed-script output |
| An idle restored window could report visible without delivering the first scheduled callback | One baseline and one intermediate callback-only trial timed out. The main thread was waiting for events. The underlying display-link cause is unresolved | Keep the failures. The final visible test starts with scroll invalidation and a refresh, as an active input workload. This change affects the measurement driver only. It does not prove callback-only wakeup is fixed |

## Drawing, scrolling and opening

English light, milliseconds. Each triple is p50 / p95 / p99.

| Containers and images | Container draw before | Container draw final | All images selected before | All images selected final |
|---:|---:|---:|---:|---:|
| 100 | 1.774 / 2.301 / 2.681 | 1.605 / 2.163 / 2.427 | 2.093 / 2.597 / 3.858 | 1.993 / 2.287 / 2.687 |
| 1,000 | 2.245 / 2.699 / 3.027 | 2.028 / 2.533 / 3.239 | 2.876 / 4.038 / 4.369 | 2.397 / 3.239 / 3.424 |
| 5,000 | 2.889 / 4.119 / 4.242 | 2.067 / 2.990 / 3.084 | 4.027 / 4.819 / 5.990 | 2.370 / 3.158 / 3.346 |
| 10,000 | 3.832 / 4.659 / 5.301 | 1.939 / 2.250 / 2.497 | 5.736 / 7.203 / 8.071 | 2.475 / 3.441 / 4.632 |
| 50,000 | 12.904 / 16.092 / 16.582 | 2.014 / 2.867 / 3.157 | 24.676 / 27.744 / 31.380 | 2.369 / 2.993 / 8.886 |

At 50,000 rows, the container input-to-draw triple went from 12.906 / 16.096 / 16.592 to 2.017 / 2.876 / 3.166 ms. Median texture readback was 4.731 and 4.429 ms respectively. The normal image table median changed from 2.668 to 2.722 ms and the list from 1.539 to 1.607 ms. These small increases and the 1,000-container p99 increase deserve repeat testing. The maximum constructed rows were 16 for containers, 15 for images and 12 for list mode. All 90 selected-image baseline draws exceeded 16.67 ms. Zero final draws in that case exceeded it.

Initial work remains visible. Median indexing for 50,000 pairs went from 12.54 to 12.44 ms. Local update comparison fell from 34.69 to 20.01 ms. Opening the container fixture took 25.63 then 23.23 ms, and the image fixture 74.65 then 76.36 ms. These open calls include setup. First projection cost merits further work outside the UI thread. The 60-second image age refresh, external inventory rebuilds and repeated selection edits still need longer profiles.

The 1,000-row container median in English dark went from 2.433 to 2.069 ms, Arabic light from 2.370 to 1.893 and Arabic dark from 2.329 to 1.893. Reviewed Containers, Images table and list, selected images and mixed-script wrapped logs in all four variants. Direction, columns and technical text remained legible in the captures. Pointer hover produced different row highlights across some runs. The native keyboard and component snapshot suites also passed. No new user-facing strings or design tokens.

### Scrolling with all containers selected

A separate test with all containers selected exposed an additional scan. It used the same datasets and 30 scrolls, with selection set before the first draw. The order was [before](../../tests/bench/results/2026-12-23-m3-max/bulk-before.csv), [after](../../tests/bench/results/2026-12-23-m3-max/bulk-final.csv), after, before, before, after. The baseline was `0c58855`, which already cached container ordering. The optimized run used `223e3b6`. Both builds predate the missing icon fix. This isolates the selection change from the earlier optimizations. The main fixture above uses no container selection.

| Selected containers | Draw before, ms | Draw after, ms |
|---:|---:|---:|
| 100 | 1.662 / 1.983 / 2.349 | 1.446 / 1.673 / 1.791 |
| 1,000 | 2.332 / 2.748 / 2.961 | 2.017 / 2.259 / 2.368 |
| 5,000 | 2.840 / 3.327 / 3.559 | 1.797 / 2.160 / 2.342 |
| 10,000 | 3.304 / 3.753 / 3.901 | 1.909 / 2.657 / 2.964 |
| 50,000 | 9.795 / 10.768 / 11.025 | 1.878 / 2.264 / 2.571 |

At 50,000, median initial draw including the membership check fell from 9.96 to 8.41 ms. Repeated draws constructed at most 14 rows. Across these separate, short processes, median sampled CPU time went from 2.39 to 2.10 s, peak footprint from 425.7 to 416.1 MiB and process energy from 8.74 to 7.48 J. Wakeups increased from 468 to 497. The fixture builds the selection from sorted keys. It does not time the checkbox handler or a lifecycle action. The final [four-variant captures](../../tests/bench/results/2026-12-23-m3-max/variants) include a separate post-fix render of the removal icon in the bulk toolbar.

## Streaming

One second of paced input per case with aggregate source rates, short ANSI-colored English and Arabic output, stdout and stderr, filtering, pause, scroll, resume, wrap and export of the retained snapshot. Final sequence count, bounded payload, task handles and full-scan match positions are checked. The producer uses production queues with synthetic lines. The real Docker CLI stream exercise is separate.

| Lines/s | One source before → final, ms | 32 sources before → final, ms |
|---:|---:|---:|
| 1,000 | 1,022 → 1,022 | 1,050 → 1,051 |
| 10,000 | 1,021 → 1,023 | 1,053 → 1,057 |
| 50,000 | 1,763 → 1,033 | 1,041 → 1,054 |
| 100,000 | 3,482 → 1,029 | 1,044 → 1,055 |

These are median elapsed times through final drain and validation. At 100,000 lines/s with 32 sources, wrap activation took 18.32 ms before, 20.36 ms after batching and 1.95 ms with the variable-height list. Single-source wrap took 17.41, 18.19 and 2.12 ms. Final draw p99 was 2.75 ms for one source and 2.84 ms for 32. Sustained processing of long timestamped lines, a GUI attached to 32 real Docker streams and high-rate disk export remain unqualified.

## Process and display evidence

Process counters cover the entire synthetic executable, including generation, PNG output, readback, log work and teardown. Medians of three runs, sampled approximately every 200 ms. A sample can miss the last interval. GPU utilization comes from the shared AGX gauge.

| Metric | Before | Intermediate | Final |
|---|---:|---:|---:|
| Last sampled elapsed time, s | 25.41 | 20.96 | 20.50 |
| User + kernel CPU, s | 15.97 | 13.57 | 12.85 |
| CPU as percent of one core | 62.0 | 63.9 | 62.7 |
| Median sampled RSS, MiB | 303.9 | 238.6 | 237.2 |
| Median sampled footprint, MiB | 377.8 | 317.3 | 322.6 |
| Lifetime peak footprint, MiB | 537.0 | 480.9 | 482.0 |
| Accounted process energy, J | 50.75 | 43.28 | 43.49 |
| Interrupt wakeups | 9,651 | 10,656 | 10,688 |
| Disk read / written, KiB | 80 / 13,600 | 0 / 13,600 | 4 / 13,600 |
| Peak sampled threads / descriptors | 7 / 13 | 7 / 13 | 7 / 13 |
| Median host GPU utilization | 20% | 12% | 19% |

Total CPU and accounted energy fell. Interrupt wakeups rose and CPU occupancy stayed similar. The aggregate cannot assign CPU, energy or memory savings to a single patch. Disk reads depend on cache state. Heap and trace runs were separate from the timed runs.

At selection, `vmmap` reported 1,730,074 live allocations and 175.1 MiB allocated before versus 1,730,863 and 173.2 MiB final. After closes 2, 51 and 81, allocated bytes were 14.2 / 12.9 / 13.1 MiB before and 14.4 / 13.2 / 13.2 MiB final. Late malloc resident pages were 183.1 and 164.2 MiB respectively. Across each run the fixture observed 100 weak container entities disappear and zero remaining windows per close. Each log case checked one or 32 stream task handles and zero after leaving detail. Fake feeds check cancellation while blocked. Total live GPUI subscriptions, allocation churn, glyph and texture cache occupancy remain uncounted.

Median hidden reopen through draw went from 13.22 to 12.68 ms. Baseline/final median resize was 23.56/8.02 ms, minimize 606.57/628.85 ms and restore to visibility 570.67/593.82 ms. The latter two include macOS animation. Callback intervals for completed visible runs were 16.67 / 33.35 / 33.39 ms before and 9.38 / 33.35 / 33.40 ms final. There were 240 and 360 intervals respectively. Final run medians varied from 8.31 to 33.33 ms. The changed initial input, activity and adaptive pacing preclude a refresh-rate claim. No display-presented drop count or physical input-to-photon latency was measured.

### Instruments

In separate nine-second Time Profiler recordings, `collect_rows` appeared in 390 of 6,968 target stacks before and 14 of 6,822 final. Readback appeared in 2,646 and 2,971 stacks. These are inclusive symbol matches. The fixture advances at different speeds, so equal trace durations cover different work. The Metal System Trace union of target-owned active GPU intervals was 176.64 ms before and 189.21 ms final. Individual interval p50 / p95 / p99 went from 113 / 142 / 467 µs to 113 / 201 / 479 µs. This does not establish a GPU speedup. See the [baseline](../../tests/bench/results/2026-12-23-m3-max/before-trace.json) and [final counters](../../tests/bench/results/2026-12-23-m3-max/final-trace.json).

Time Profiler and Metal System Trace also attached to the release GUI. An initial longer Metal export timed out and the shorter paired recordings completed. Allocations and VM Tracker could not attach on this host. Energy Log was unavailable as a template and Power Profiler reported macOS unsupported. Used `sample`, `vmmap`, `proc_pid_rusage`, `proc_pidinfo` and IORegistry alongside Xcode. Raw process and frame logs are included. System traces and memory maps stay local because they may identify unrelated applications.

## Docker and virtualization

The guest manifest at `4eea5c6` described Linux 7.3.10, Alpine 3.25.1, EROFS, Engine 29.10.2, API 1.57 and BuildKit 0.35.2. Verified kernel and root hashes and compared guest code and recipes with the tested branch. Used the pinned arm64 CLI 29.10.2, Compose 5.8.1 and Buildx 0.39.1. No Docker Desktop dependency, personal context or system socket link. The fixtures used ad hoc signed release bundles under private temporary homes. This does not exercise notarized installation.

Nine selected packaged tests passed. Ten CLI requests shared a single boot. Running, paused and restarting containers prevented idle stop. A later request reactivated the engine. Bind approval, denial and revocation, volume download boundaries, offline factory reset, SIGKILL recovery with persistent volume and disk growth, TTY run and exec, follow, attach, BuildKit and NAT and userspace loopback forwarding passed. After 140 canceled follows the bridge remained usable. Docker save moved 2,215,744,000 bytes with 229,376 bytes of daemon RSS growth over 349 samples.

In the separate 4 GiB memory fixture a 2 GiB guest workload moved the VZ worker from 395.1 to 2,479.2 MiB physical footprint. The engine reported stopped at 4,176 ms with the four-second fixture timeout. The worker and helper were gone by 4,276 ms. Guest memory is already represented in the VZ worker. Never add guest totals to host totals.

The [short soak](../../tests/bench/results/2026-12-23-m3-max/runtime.jsonl) used two vCPUs, 2 GiB, a 4 GiB disk, userspace networking and a 30-second timeout. Cold and warm Docker version took 2.375 s and 20.7 ms. Three release GUI launches reached observed socket acceptance in 1.554, 0.314 and 0.377 s. The test built and loaded a scratch image, pulled pinned nginx, followed a steady container, ran two Compose up/down cycles, resolved a service name, fetched a forwarded page, issued a restricted prune and verified a volume marker. A 45-second workload took 108.7 s including setup, idle and reconnect. Other build and diagnostic work overlapped this smoke run. Treat these timings as observations only.

| Phase, footprint / RSS in MiB | GUI | Daemon | Helper | VZ worker |
|---|---:|---:|---:|---:|
| Passive | absent | 6.6 / 14.3 | absent | absent |
| Ready | absent | 20.6 / 32.1 | 12.9 / 19.3 | 287.9 / 447.0 |
| First Compose | 282.6 / 127.2 | 21.6 / 33.8 | 26.6 / 33.5 | 491.0 / 657.2 |
| Work removed | 283.2 / 127.8 | 14.7 / 33.9 | 26.6 / 33.5 | 491.1 / 658.0 |
| Idle stop | 92.3 / 127.2 | 11.2 / 34.0 | absent | absent |
| Daemon replaced | 92.3 / 127.3 | 6.9 / 15.4 | absent | absent |

The worker and helper exited within 30.2 seconds of the empty observation. The GUI remained open and accepted connections appeared on the replacement daemon after 166 ms. No VZ worker reappeared during the two-second passive check. The shipping idle timeout is 300 seconds. Reconnection is measured by accepted Unix sockets, not by the first successful user action.

A [second run at `c42d189`](../../tests/bench/results/2026-12-23-m3-max/runtime-720s.jsonl) exercised the regular five-minute Compose cycles for 720 seconds of workload and 781.3 seconds overall. Four Compose cycles passed, including DNS, loopback HTTP, log follow and volume marker checks. Across 24 steady samples the GUI held 20–21 descriptors, the daemon 33–36, the helper 9 and the VZ worker 17–18. Worker footprint was 454.7 MiB in the first steady sample and 455.9 MiB in the last. Idle stop took 30.3 seconds. The GUI connected to the replacement daemon after 1.14 seconds. The engine stayed stopped and no fixture processes remained after teardown. Other builds overlapped setup and the last cycles, so these are functional observations. Host disk changes could not be attributed solely to this test. These runs do not establish long-term stability.

The [post-merge release smoke test](../../tests/bench/results/2026-12-23-m3-max/runtime-merged.jsonl) repeated the 45-second workload with the Manta integration. Two Compose cycles passed. The worker and helper were gone 30.31 s after the empty observation, and the GUI connected to the replacement daemon after 0.176 s. The engine remained stopped during the passive check.

## Release recommendation

1. Keep M4-14, M9-10 and M11-07 open. Run the full 72 hours on a dedicated Mac with controlled real sleep/wake, network changes, recorded clock offsets, bounded growth and measured disk return. This session covered injected host events only. No laptop sleep or network disruption was forced.
2. Repeat with at least 30 matched pairs per lifecycle condition, a signed distribution build and a controlled foreground display. Investigate the idle display-link stall and inactive pacing. Capture presentation, accessibility, allocation and subscription evidence before a frame-rate or leak claim.
3. Profile the first 50,000-row image projection, changing snapshots, large selected container sets, wakeup rate and long-line throughput. Preserve per-engine invalidation, anonymous opt-in registry behavior, destructive confirmation, bounded delivery and the desktop design. Qualify other platforms independently.
