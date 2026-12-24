# M6-17 · Retained memory

The reviewed 76.75 → 117.49 MiB result reproduced at **77.13 → 117.94 MiB** in an instrumented release process. The increase is 40.81 MiB. It includes a large readback effect, allocator pages, increased graphics allocation and some additional live objects. No application cache purge, allocator pressure relief, forced collection or forced Metal eviction was used.

## What the counters can explain

The same ready 10-row 1440 × 900, 2× reference window settled for five seconds before and after 201 combined batches. This included 1,005 transitions, window resizes, activity changes, log bursts, forced draws, image readbacks and 203 verified releases. The [observations in bytes](results/ownership.csv) include the separate processes below.

| Independent view | Initial | Final | Interpretation |
|---|---:|---:|---|
| Physical footprint, MiB | 77.13 | 117.94 | Task VM ledger, +40.81 |
| Live Rust allocations, MiB | 23.49 | 25.18 | System allocator wrapper, +1.69 and 309 blocks |
| Malloc in use, MiB | 31.97 | 37.62 | +5.65, includes the Rust allocations |
| Allocator arena, MiB | 71.03 | 95.03 | +24 reserved, includes free and uncommitted space |
| Metal device allocation, MiB | 28.34 | 31.64 | +3.30, resources can overlap VM categories |
| Window count | 1 | 1 | Identical checkpoint configuration |

Rounded dirty categories from the two macOS `footprint` reports account for most of the physical change. Malloc Large went from 11 to 32 MB, Malloc Small from 26 to 42 MB, IOAccelerator graphics from 8,432 KB to 12 MB and CG Image rose to 528 KB. IOSurface stayed at 20 MB and unmapped graphics stayed at 3,696 KB. The two malloc classes therefore added about 37 MB of dirty memory for about 5.65 MiB more in-use allocations. This difference includes reusable pages and fragmentation. It cannot be assigned wholesale to live Rust objects. Adding the allocator, resident, physical and GPU totals would count the same memory several times.

## Isolation

Each row represents a fresh process, with a new but equivalent reference window and five seconds of quiet at all three checkpoints. The second pass repeats the same work in that process. Controls include fixture setup and teardown. These rows overlap in the resources they exercise.

| Work per pass | Footprint in MiB, start → first → second | Rust live change by second, MiB | Malloc live change, MiB |
|---|---:|---:|---:|
| 40 redraws | 77.30 → 79.13 → 81.17 | <0.01 | +0.25 |
| 40 open / close pairs | 76.84 → 81.28 → 82.72 | <0.01 | +0.62 |
| 40 ten-row replacements | 76.92 → 79.89 → 80.99 | <0.01 | +0.29 |
| Four 10k replacements | 77.63 → 85.78 → 109.20 | +0.08 | +0.50 |
| 40 layout changes | 77.31 → 79.34 → 80.78 | +0.05 | +0.37 |
| 40 theme changes | 77.24 → 80.91 → 82.06 | +0.05 | +0.58 |
| 40 English / Arabic changes | 76.53 → 81.59 → 82.72 | +0.11 | +1.27 |
| 15 resize pairs | 77.14 → 78.64 → 81.02 | +0.02 | +0.29 |
| 10 overlay cycles | 76.61 → 79.92 → 81.83 | +0.09 | +0.54 |
| Two 1,000-line bursts, one stream | 76.80 → 96.55 → 97.31 | +0.10 | +1.43 |
| 20 forced image readbacks | 76.55 → 98.33 → 99.61 | <0.01 | +0.22 |

- In the readback-only run, Malloc Large ended at 31 MB against 11 MB in the redraw control. One uncompressed 2880 × 1800 × 4 frame is 19.78 MiB. Rust live bytes changed by −28. Metal ended at 28.64 MiB in both runs. The evidence isolates a roughly one-frame allocation effect of the capture path. It does not prove which framework owns every page.
- The 10k test shows the largest residual uncertainty. All weak references to replaced container maps expired, including the second pass. Rust live bytes were identical at the two post-work checkpoints. Malloc in use changed by only 5,520 bytes between them. Physical footprint still grew 23.42 MiB. A late `footprint` command missed that PID, so only synchronous counters qualify for that checkpoint.
- Layout cycling added about 50 KiB of Rust data across both passes. Language switching is an upper bound on incremental text shaping, fonts, glyphs and localized assets combined. It cannot separate CoreText from the GPUI atlas. Theme and overlay passes reuse images and icons. Neither individually reproduces the combined increase.
- Creation observers tracked Desktop, ContainerView, ResourcesView, SystemView and Environment. The standard single-window cases recorded 1, 3 and 5 cumulative creations of each, with the expected extra creations for explicit reopens and log fixtures. Close checks require no GPUI windows and dead Desktop and ContainerView weak handles. These checks do not enumerate subscriptions or count every worker channel. The managed sampler now drops the strong map before awaiting measurements and keys its cache by weak identity. Cancellation still depends on target and task lifetime.
- The running older fixture's median active footprint was 336.57–336.59 MiB across complete 100-batch groups from 702 through 1,201. Those samples include repeated resize and readback work. Its reference-window baseline, these active readings and a normal visible desktop measure different states.

The allocation probe ran out of tree on the cohort revision, using a forwarding Rust global allocator, system malloc statistics, task VM information, Metal device allocation and root render counters. Local data live in `target/qualification/hardening/continuation/memory`. The isolated scripts are `memory.py`, `diag.py`, `ablate.rs`, `meter.rs` and `meter.m`. The measurements bound the suspected sources. They leave object-level ownership of the remaining native allocations open.

## Default application with a stopped engine

The [previous 120.1 MiB result](engine-lifecycle.md) reproduced at **120.17 and 119.38 MiB** on the new default release after two 20-second measurement windows. The preview ended at 91.52 and 76.45 MiB over its shorter intervals. The default still exceeded the 100 MiB goal. Both default reports showed roughly 32 MB IOSurface, 31 MB Malloc Large, 23 MB dirty IOAccelerator graphics and 21–22 MB Malloc Small. They sent no guest start request. The difference already existed on main and #168.

One temporary default-build variant could omit exactly the [workspace glow](../../../../crates/marsa-gui/src/desktop/background.rs) for attribution. The [four launches](results/background.csv) used the same executable, fresh profiles and stopped owner, five seconds of settling and about five seconds of sampling in on / off / off / on order. The actual change was confined to a copy of the source.

| Counter | Normal background | Omitted in diagnostic |
|---|---|---|
| RSS, MiB | 153.92 / 154.59 | 107.56 / 106.52 |
| Peak physical, MiB | 326.47 / 327.80 | 278.42 / 279.69 |
| Final footprint, MiB | 120.30 / 121.03 | **264.16** / 72.99 |
| Malloc Large dirty | 31 MB both | No reported region in either |
| IOAccelerator graphics dirty | 24 MB both | 10 MB / 8,432 KB |

The effect explains about 47 MiB of **resident** difference. The 1280 × 800 source passes through the GPUI SVG decoder at 2×. One BGRA raster at this scale is 15.625 MiB. The measurements localize most of the extra allocation to the background path. They do not identify two specific retained Rust rasters. In the first omitted case the process started near 72.5 MiB then climbed to 264.16 MiB with 187 MB of owned unmapped graphics. RSS remained at 107.56 MiB. This outlier is part of the result. The additional graphics charge is not attributable to the glow.

The preview already uses its own background path. Removing or downsampling the default artwork would alter the visual result. The diagnostic flag and branch were never added to the product. A quality-preserving reduction in active default-renderer memory remains open.

## Three combined passes without restarting the process

A second instrumented process on the UI correction at `77e488a6` repeated the same 201-batch sequence three times. Each pass began and ended with the same ready window and five-second settling interval. [Raw checkpoints](results/repeated-memory.csv) include both sides of each boundary. Totals were 603 batches, 3,015 transitions, 42 log delivery bursts and 609 releases including reference windows.

| Batches completed | Physical MiB | RSS MiB | Live Rust bytes | Malloc bytes in use | Metal bytes |
|---:|---:|---:|---:|---:|---:|
| 0 | 76.938 | 98.719 | 24,639,266 | 33,581,696 | 29,720,576 |
| 201 | 118.063 | 140.656 | 26,408,959 | 39,506,608 | 33,177,600 |
| 402 | 118.407 | 141.016 | 26,409,327 | 39,561,552 | 33,177,600 |
| 603 | 118.423 | 141.047 | 26,410,063 | 39,598,768 | 33,177,600 |

The first pass added 41.125 MiB. The second added 0.344 MiB and the third 0.016 MiB. From 201 to 603 batches live Rust grew by 1,104 bytes, total malloc in use rose by 92,160 bytes, and Metal allocation held steady. This demonstrates a short-run plateau under this repeated workload. The retained level remains high, and small continued changes prevent a universal bound or long-duration leak clearance.
