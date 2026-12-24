# Desktop endurance and stream checks

This is an isolated macOS measurement of the GPUI preview. It uses the real Desktop, viewport, command bindings, settings routes and log queues with synthetic data. The [packaged runtime protocol](../../../../tests/bench/README.md#72-hour-protocol) separately requires a dedicated VM runner. No real Docker endpoints or VM participate here.

## Timed qualification status

The candidate started the full timed sequence at **2026-12-24 10:50:09 UTC**. **Stage A completed** at 11:20:19 UTC. The first 268 batches earned 1,803.916 seconds with 1,340 combined transitions, 17 bursts and 205 releases. Across the first and last active checkpoints CPU averaged 3.89% of one logical core. Combined switch draw P50/P95/P99/max was 5.687/12.790/15.570/19.280 ms. At 11:39:53 UTC the same process was **running Stage B** with 443 batches, 2,977.3 cumulative credited seconds, no excluded batches, no abnormal exits and no errors. The 24 h and 72 h thresholds had not been reached. The timed process remains pinned to the intermediate `after.bin` and uses simulated transitions. See [live progress and trace](#read-and-resume) for later status.

The active checkpoint median footprint was 310.08 MiB for batches 151–201 and 334.78 MiB for 202–268. Batch 202 changes from frequent teardown to window reuse. For like-for-like groups after that change the medians were 336.46 MiB at 202–301 and 336.47 MiB at 302–401. Those active readings include readback and cannot establish long-run stability.

The separate `6ddabcfb` accelerated replay on `resource-full.bin` completed 201 batches, 203 releases, 1,005 switches and 14 bursts in 98.97 s with no errors. P95 was 7.99 ms for switching and 23.47 ms for reopening. The five-second reference footprint went from 76.75 to 117.49 MiB (+40.74 MiB). Peak was 372.27 MiB. An earlier `a09589b7` replay showed 76.59 → 118.00 MiB. The persistent increase reproduces across builds. These two runs earn no timed credit. Local traces are in `soak-stress-rows` and `soak-stress-validated` under the hardening output.

## Instrumentation and early diagnostics

The first smoke attempt aborted at a **test assertion**. It checked menu dismissal inside the same key event. A second GPUI update now checks closure after dispatch unwinds, following the gallery. The second smoke attempt delivered all four bursts. A deliberately malformed fixture exposed that the initial supervisor accepted an earlier window release as the final one. It now validates the last release against the most recent opening and switch. Process-control checks covered this case, isolation, concurrent starts, interruption, resumption, exclusion of a simulated long pause and premature exit. No actual system sleep was induced. Raw attempts remain under `target/qualification/hardening/soak-*`.

The first accelerated stress pass used the intermediate `smoke2.bin` (SHA-256 `d19a4bc50f55b089bb595f92408baf8f473700f5da2a9ab19691cd1b747a8ec5`). It replaced inventories with the same ten rows. Later builds also change the worker lifecycle during replacement. In one process, 201 batches delivered 1,005 combined design, presentation and theme transitions, 603 Settings and environment menu round trips, 201 onboarding previews, 200 reopens and 14 log bursts. Every workspace passed the release assertions. The program ran for 98 seconds. This profile used **intrusive** diagnostics alongside other host workloads. Tables use the nearest-rank percentile method.

| Point | Physical footprint MiB | RSS MiB | Threads | Descriptors |
|---|---:|---:|---:|---:|
| Initial Lagoon window after five seconds | 76.5 | 98.6 | 5 | 7 |
| Batches 11–50, P50 | 326.8 | 146.9 | 6 | 9 |
| Batches 51–100, P50 | 327.3 | 147.1 | 6 | 9 |
| Batches 101–150, P50 | 327.3 | 147.6 | 8 | 9 |
| Last ten batches, P50 | 327.4 | 146.4 | 7 | 9 |
| Fresh reference window immediately after stress | 130.3 | 144.0 | 7 | 9 |
| Reference after five seconds | 117.6 | 139.8 | 7 | 9 |

Peak footprint reached 372.2 MiB. The settled window exceeded 100 MiB. The 41.1 MiB footprint increase deserves longer observation. The active readings include Metal snapshot work. In four active `vmmap -summary` checks, dirty `owned unmapped (graphics)` held at 187.6M across 34 regions and allocated malloc bytes at 39.5–39.9M. After settling, dirty bytes in that graphics category fell to 3696K and malloc to 37.4M. These are vmmap units. Malloc includes allocations from both Rust and native libraries. The 653.9 ms maximum synchronous switch draw coincided with a vmmap snapshot at switch 758. Keep this sample in the raw data. The 1,005-draw median and P95 were 4.10 and 7.58 ms. This is a simultaneous theme, layout, view and sometimes locale change.

No CoreAnalytics diagnostic appeared on the captured streams. The [previous queue experiment](../coreanalytics.md) cannot establish cleanup here. In `soak-stress-2`, restricted `leaks` output at batches 170 and 201 flagged the same two NSMutableArray objects and their storage, 352 bytes total. An independent `MallocStackLogging=lite` run in `soak-stack-2` exercised 100 changes including 19 batches in a single workspace. In this diagnostic, vmmap showed allocated bytes rising by 6.6M. Dirty `Malloc Large (empty)` rose from zero to 21.5M, evidence of retained allocator capacity. Both initial and final `leaks --readonlyContent --fullStacks` samples showed the same allocation addresses and four blocks totaling 432 bytes with instrumentation. Both traces passed through GPUI Component's default or monospace font lookup, [zed-font-kit](../../../../third-party/gpui/zed-font-kit-0.14.1-zed/src/sources/core_text.rs), core-text 21.0.0 descriptor lookup and CoreText. The stacks identify where these arrays were allocated. Their ownership remains unresolved. No vendor code or memory-management rules changed. The added descriptors in the independent run were opposite ends of one local Unix socket pair in that process. The pair appeared after the first log runtime, consistent with Tokio 1.55's global Unix signal driver. This did not grow per burst.

## Accelerated stress on the candidate

The saved release fixture `after.bin` (SHA-256 `707da046fd81ac38af115552d92c53df32b675e012b11793fc5f0e4d2f0574b4`) completed 201 batches in 97.9 seconds. All 203 workspace releases passed, including two reference windows. The run had zero excluded batches, abnormal exits or supervisor errors. This is accelerated coverage only. No timed stage earns credit here. Raw data is in `target/qualification/hardening/soak-stress-final/{progress.json,trace.jsonl}`. This run omitted vmmap, leaks and stack logging. The timed fixture ran concurrently for the last 83 seconds and during the subsequent 100,000-row experiment. Each sampler targeted only its own PID. The host GPU gauge includes all workloads.

| Point | Physical footprint MiB | RSS MiB | Threads | Descriptors |
|---|---:|---:|---:|---:|
| Initial Lagoon window after five seconds | 77.1 | 99.0 | 5 | 7 |
| Batches 11–50, P50 | 326.7 | 147.7 | 7 | 9 |
| Batches 51–100, P50 | 327.5 | 147.8 | 7 | 9 |
| Batches 101–150, P50 | 327.5 | 148.2 | 7 | 9 |
| Batches 151–191, P50 | 327.9 | 148.6 | 7 | 9 |
| Last ten batches, P50 | 328.2 | 147.5 | 6 | 9 |
| Fresh reference window immediately after stress | 131.1 | 145.1 | 6 | 9 |
| Reference after five seconds | 118.4 | 140.9 | 6 | 9 |

Peak physical footprint was 373.1 MiB. Across the active groups above, P50 footprint increased by 1.5 MiB (0.5%). The two settled checkpoints differed by **+41.3 MiB (+54%)**. Both builds show a similar persistent step above the 100 MiB goal. The earlier allocator and graphics evidence explains only part of that step. A leak or continued growth over hours remains possible. The idle connection timer was pending at all 201 active checkpoints and ready at both settled ones. Threads ranged from 6 to 9 during work. Descriptor count stayed at nine after the first burst.

| Measurement in ms | Count | P50 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| Window reopen through first draw | 200 | 15.18 | 19.83 | 39.03 | 207.38 |
| Combined switch draw | 1,005 | 4.48 | 7.89 | 8.69 | 16.40 |
| Apply options through draw | 1,005 | 4.57 | 7.96 | 8.76 | 16.48 |
| Separate texture readback | 1,005 | 8.48 | 14.65 | 15.29 | 17.09 |

The reopen outlier was batch 164. These samples exclude inventory generation, indexing and launch. Between the initial settled and final opening checkpoints, 86.7 seconds of accelerated work used 53.7% of one core on average. The PID energy counter increased by about 1.9 J/s. Median host GPU utilization across 49 periodic samples was 12%. Neither the instrumentation nor other applications were isolated from that GPU reading. Workload and instrumentation differ between these builds, precluding a controlled performance comparison.

## Reproduce

Use the [native build instructions](../../../../tests/bench/README.md#native-desktop) with both `qualification,design-preview` features. Copy the release test binary so a subsequent build cannot replace it. Run with Python 3.11 or later. Each initial invocation creates its own private directory.

```sh
q=target/qualification/hardening
python3 -B tests/bench/hardening-soak.py "$q/after.bin" "$q/smoke" --through smoke
python3 -B tests/bench/hardening-soak.py "$q/after.bin" "$q/stress" --through stress
python3 -B tests/bench/hardening-soak.py "$q/after.bin" "$q/endurance" --through 72h
```

Use one command at a time on an otherwise idle Apple silicon host. The [supervisor](../../../../tests/bench/hardening-soak.py) sets a fresh HOME, a private socket path and a clean environment. It never requests activation, sends system input, changes power policy or writes screenshots. It samples only its child except for the optional machine-wide GPU gauge. The [native fixture](../../../../crates/marsa-gui/src/desktop/review/v3/endurance.rs) opens hidden, unfocused GPUI windows with reduced motion. Keep the machine's normal sleep settings.

| Stop after | Work | Earliest credited duration |
|---|---|---:|
| `smoke` | Four complete batches, one at each stream rate | Untimed |
| `stress` | 201 accelerated batches in one process | Untimed |
| `A` | Interactive stress with a 1.2 second pace between changes | 30 min |
| `B` | A plus two hours of the same mixed workload | 2 h 30 min |
| `24h` | A and B plus the first 24 hours of C | 26 h 30 min |
| `72h` | A and B plus all 72 hours of C | 74 h 30 min |

A full timed run includes the shorter timed stages. Accelerated batches never count toward them. The first 201 batches close the workspace every batch. Subsequent batches reuse it until the next stream exercise, every 20 batches. This combines process reuse, frequent teardown and longer sessions. Each batch does the following.

1. Replace ten container and image summaries, alternating one worker between paused and exited. Open the onboarding preview, dismiss with Escape and assert that the editor is gone.
2. Switch layouts, flip Table/Cards, change theme and alternate search and status predicates five times. Check the active design, view, entity identity, query and Running count. Use English and Arabic. Draw and read back the native frame.
3. On three of those changes, use keyboard routing for Settings and Containers. Open the environment menu by pointer, check the popup context and dismiss it with Escape.
4. Resize to 1024 and back to 1440 logical pixels. Verify each width through GPUI. On Overview, switch between a simulated unreachable environment with monitoring off and the ready local fixture with monitoring on. Check the derived engine state. These transitions have no live transport or sampler.
5. At the checkpoint, check one window, no service or inventory reader, an installed search subscription and no retained container stream tasks. On close, check the window list and weak Desktop and ContainerView handles. An expired handle does not measure Metal command queue lifetime.

## Stream coverage

The [source](../../../../crates/marsa-gui/src/services/qualification.rs) paces one second of mixed English and Arabic lines per burst. The first four batches exercise 100, 1,000, 5,000 and 10,000 lines per second in turn. Later bursts rotate those rates. One source produces the 100 and 5,000 cases. The other rates are totals across 32 sources. The [production delivery path](../../../../crates/marsa-gui/src/services.rs) bounds each source to 64 queued readings and two output batches. A log batch has a 16 ms interval, 2,048 lines and a 128 KiB byte budget. The [container view](../../../../crates/marsa-gui/src/screens/containers/logs.rs) keeps at most 8,000 lines and 2 MiB of counted line payload with default settings. A paused view holds a separate snapshot. Shared lines, indices, queued data and view objects mean the process may retain more than this byte budget. Producers wait on full queues. The combined view coalesces redraw requests behind one 16 ms timer, and a pending search sets a dirty flag for a follow-up scan.

The [log fixture](../../../../crates/marsa-gui/src/screens/containers/qualification.rs) draws as batches arrive and exercises search, source filtering, pause, scroll, resume, wrapping and export. It compares the filtered index with a complete scan and checks delivery counts, bounded retention and task release on return. At 10,000 lines, the reader received 10,000 and retained the last 8,000. The source bar discloses a 32-source cap, but the viewer does not indicate how many buffered rows have expired. Copy and save use the retained buffer. A count check cannot establish per-source order or detect a duplicate replacing a missing line.

Delivery duration includes pacing, reads and rendering. The fixture requests a scroll while paused without measuring its visual anchor. It exercises the Logs view in isolation, leaving unrelated-page responsiveness, full workspace redraw frequency and sustained, uninterrupted streams unmeasured. Native event-stream loss, cancellation during a live read and real socket recovery also remain open.

The candidate completed all 14 bursts. The draw distribution pools frames for each rate. The 12 ms fixture delay and readback between draws affect the observed frame count.

| Total lines/s | Sources | Bursts | Maximum delivery ms | Draws | Draw P95 ms |
|---:|---:|---:|---:|---:|---:|
| 100 | 1 | 3 | 1,021 | 166 | 1.12 |
| 1,000 | 32 | 4 | 1,049 | 222 | 1.54 |
| 5,000 | 1 | 4 | 1,028 | 217 | 1.85 |
| 10,000 | 32 | 3 | 1,047 | 166 | 1.84 |

## Read and resume

```sh
cat "$q/endurance/progress.json"
tail -n 10 "$q/endurance/trace.jsonl"
python3 -B tests/bench/hardening-soak.py "$q/after.bin" "$q/endurance" --through 72h --resume
```

Use Ctrl-C for a controlled interruption before resuming. A lock prevents concurrent resumes. The supervisor checks the SHA-256 of the copied executable and the target stage, then starts a fresh process and private HOME at the next batch after the last complete one. A resumed run proves cumulative exercise. Record every attempt when assessing uninterrupted uptime. A controlled stop records `interrupted` and a failed attempt records `failed`. After an unclean termination a stale `running` record can remain. Check the timestamp, listed processes and advancing batch count before attributing active time.

- `progress.json` is atomically replaced at batch boundaries. `active_us` sums credited monotonic durations. The `reached` array records cumulative timing thresholds. Batches lasting 20 seconds or more, wall-clock reversals and wall versus monotonic differences of at least 50 ms receive zero credit. The gap detector is conservative. It cannot identify the reason for a pause. A 75-second stall fails the runner. Partial batches and time between attempts have no credit.
- `trace.jsonl` rotates at 32 MiB with seven backups. Each sample includes a Unix timestamp. Approximately every two seconds in accelerated runs or every 30 seconds in timed runs, the supervisor records cumulative CPU nanoseconds, wakeups, energy nanojoules, current RSS, physical footprint, peak footprint in bytes, thread and descriptor counts and host GPU percentage when available. Compare deltas only within one PID. Counters are also read at native checkpoints. Initial and final reference checks use the same 10-service Lagoon table at opening and after five seconds. A long-run checkpoint is independent of the existing V3 vmmap allocation series.
- Native `switch` and `frame` rows split GPUI synchronous draw, fixture request through draw and Metal texture readback in microseconds. They exclude OS input handling and presentation. Full observer counts, live queue depths, individual GPU allocations and per-app GPU completion are unavailable here. `completed` means validated workload delivery and release. Review trajectories, errors and prior attempts before declaring stability.

## Separate 100,000-row experiment

The optional matrix override uses 100,000 containers and 100,000 images, with 20 Compose projects. Each case runs in its own process. The standard suite retains its existing eight sizes. Action timings include direct model changes, refresh and synchronous draw. In this matrix search sets the query to `worker-20` directly. The accelerated stress run separately exercises the GPUI text input subscription. To repeat one case, use a fresh directory and change the design or phase for other combinations.

```sh
home=$(mktemp -d /tmp/marsa-explore.XXXXXX)
env -i PATH=/usr/bin:/bin HOME="$home" DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_REVIEW=matrix MARSA_REVIEW_EXPLORATORY=1 MARSA_REVIEW_PROJECTIONS=1 \
  MARSA_REVIEW_DESIGN=harbor MARSA_REVIEW_PHASE=table "$q/after.bin" >"$home/run.csv"
```

The first exploratory build, `smoke.bin`, finished all eight combinations under concurrent host load. The 30 draws in each cell yielded P95 values from 3.53 to 3.85 ms. Search took 10.5–11.1 ms, Running 28.1–37.0 ms and sort 32.1–36.0 ms. Peak physical footprints sampled every 150 ms plus sampler cost ranged from 545 to 564 MiB including generated inventories and texture readback. This single pass in `explore-1` has no matched baseline or settled idle window.

The candidate repeated all eight cells with the same instrumentation. Each completed 30 draws and released the window. See `explore-final/*.csv` for action and frame timings and the adjacent JSONL files for sampled PID counters. The ranges below span cells. With one launch per cell they cannot separate design cost from variability.

| Candidate measure | Range |
|---|---:|
| Snapshot indexing | 30.1–38.7 ms |
| First projection | 29.9–34.4 ms |
| Scroll draw P95 | 3.38–4.01 ms |
| Search | 10.6–11.7 ms |
| Clear search and filter Running | 28.1–40.9 ms |
| Sort | 31.4–39.4 ms |
| Select all | 5.6–6.9 ms |
| Unfiltered Table or Cards switch | 4.7–5.7 ms |
| Unfiltered layout switch | 4.6–5.5 ms |
| Sampled peak physical footprint | 547–555 MiB |

The first hidden window took 117–166 ms in seven cells, and **1,003 ms for Harbor Cards**. During that launch the PID accumulated about 6 ms of CPU time between samples 713 ms apart. This suggests a delay outside sustained CPU computation. The responsible wait or scheduling delay is unknown. The first draw interval starts after data generation and indexing, and includes the first projection. It cannot represent launch-to-input time.

## Continuation at the reviewed head

The original `after.bin` process and evidence were left in place throughout follow-up qualification. At 2026-12-24 13:20:21.956 UTC it reached **B** on batch 1,341 with **9,006.252168 active seconds**, 301 periodic samples and 259 releases. One attempt, zero excluded batches, zero abnormal exits and zero errors. At batch 1,343 its active P50/P95 footprint was 336.47 / 351.36 MiB. Threads ranged from 5 to 8 and descriptors from 7 to 9. Request-to-draw P50/P95 was 5.578 / 14.240 ms. This is an intermediate binary built before the reviewed `102371ee`. An exact clean tree association for that earlier executable is unavailable. Its recorded SHA-256 remains authoritative.

For the final corrective revision the independent binary path is `target/qualification/hardening/continuation/<full-head>.bin`. The associated `.manifest.json` records the Git commit and tree, build command, host, toolchain, SHA-256, immutable file mode, UTC launch time and output directory. Its run has a new `endurance-<full-head>` directory. Check the matching head in [Draft #170](https://github.com/nasraldin/marsa/pull/170) for the actual digest and live-run checkpoint at handoff. These values must be recorded after committing to avoid a circular reference to the commit hash.

The earlier test continues concurrently by request. Launch the new one only after the active timing, compilation and stress work ends. The new run receives no earlier credit. Both fixtures share the host, so use their results for continuity and retention trends. Absolute performance remains sensitive to background load. Only the runner's credited active time advances the 74 h 30 min total.
