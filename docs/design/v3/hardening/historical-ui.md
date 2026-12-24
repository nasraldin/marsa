# M6-17 · Historical UI comparison

**Scope.** Independent locked release builds on the same M3 Max and macOS installation. The [revision and binary manifest](results/builds.csv) covers the production main checkout, the exact #168 parent, archived V1 and V2, V3 before this hardening phase and both current controls. The last two share UI source. The later build also contains the lifecycle deadline correction. None of the historical product worktrees was edited.

## Matching rules

- Separate detached Git worktrees, output directories and processes. The first shared-target experiment was discarded. Third-party build caches were cloned to independent directories. First-party build directories were invalidated before rebuilding historical executables. Main and #168 use default features. V1 through V3 use their opt-in design preview. The latest normal entry point also ran separately.
- Two distinct comparisons avoid assigning changes in unrelated code to the layout registry. The stopped-engine test launches real entry points. The shared interaction workload uses the actual ContainerView implementation in each version, mounted directly in the same native window. Its temporary driver lives in a copy of the corresponding source outside the worktree. The only state adapter is the historical selection representation. This isolates table behavior and excludes navigation, sidebar, Overview and engine service costs.
- Each table process starts with an empty English light window, requests 1280 × 800 logical points, then supplies the same generated data after 1.3 seconds. One image per container, two tags, 20 Compose projects, one in three containers exited and the rest running. One snapshot, 30 evenly spaced scroll positions, ten Running / All changes, ten select-all / clear operations and ten forced unchanged redraws. The script waits 18 ms between steps and five seconds at the end. Selection uses set assignment to drive the same workload on each historical view.
- Three fresh processes per size and version. The middle pass reversed order. The client-only correction was measured separately after the six-way block. Times below are medians of the three processes. Scroll, filtering, selection and unchanged redraw are medians of the per-process nearest-rank P95s. [All measurements](results/history.csv) retain individual values, including first launches. Window-server polling detects the first visible window. It cannot identify first content presentation. The input and draw intervals end at synchronous GPUI draw completion. See [presentation](interaction.md) for the separate Metal experiment.
- CPU time and process energy estimates cover the sampled interval from about 1.2 seconds after spawn through the first idle marker, including fixture generation. Physical footprint and RSS use the last process sample before exit. Peak is the lifetime high-water mark. GPU is the median sampled utilization of the whole host, including other applications. The older endurance process continued throughout. No claim of dedicated-machine accuracy.

## Interaction times

All values are milliseconds. Snapshot excludes generating the dataset. Initial includes publication, projection and the first draw. Filter, select and scroll include their draws.

### 1,000 containers

| Revision | Snapshot | Initial | Scroll | Filter | Select | Redraw |
|---|---:|---:|---:|---:|---:|---:|
| main · 39f8f630 | 0.41 | 10.84 | 5.01 | 5.26 | 4.93 | 3.57 |
| #168 · acd017d2 | 0.53 | 11.82 | 4.52 | 4.93 | 4.05 | 2.43 |
| V1 · dd438d16 | 0.70 | 16.50 | 4.54 | 4.84 | 4.05 | 3.65 |
| V2 · e0bf3bd8 | 1.03 | 16.07 | 4.15 | 4.22 | 3.58 | 3.05 |
| V3 before · 9ef48bba | 0.60 | 12.94 | 4.45 | 4.61 | 4.45 | 2.35 |
| V3 UI fixes · 77e488a6 | 0.60 | 13.31 | 4.46 | 3.87 | 4.03 | 3.23 |
| V3 latest · 4cbcdad6 | 0.45 | 13.80 | 4.45 | 3.58 | 4.37 | 3.39 |

### 50,000 containers

| Revision | Snapshot | Initial | Scroll | Filter | Select | Redraw |
|---|---:|---:|---:|---:|---:|---:|
| main · 39f8f630 | 14.62 | 40.12 | 34.21 | 29.78 | 40.97 | 31.04 |
| #168 · acd017d2 | 16.72 | 22.29 | 4.36 | 21.31 | 12.71 | 2.41 |
| V1 · dd438d16 | 21.95 | 25.89 | 4.03 | 14.98 | 11.52 | 2.46 |
| V2 · e0bf3bd8 | 18.62 | 23.49 | 4.19 | 23.45 | 11.56 | 2.25 |
| V3 before · 9ef48bba | 18.14 | 20.24 | 4.34 | 21.64 | 4.46 | 2.22 |
| V3 UI fixes · 77e488a6 | 17.48 | 20.48 | 4.61 | 20.11 | 5.00 | 2.18 |
| V3 latest · 4cbcdad6 | 15.95 | 19.13 | 4.43 | 20.73 | 5.47 | 2.76 |

## Process costs

Window and CPU in milliseconds, energy in mJ, memory in MiB, host GPU in percent.

### 1,000 rows

| Revision | Window | CPU | Energy | Footprint | RSS | Peak | Host GPU |
|---|---:|---:|---:|---:|---:|---:|---:|
| main · 39f8f630 | 600.60 | 426.58 | 785.79 | 75.08 | 106.38 | 273.30 | 8.50 |
| #168 · acd017d2 | 597.50 | 278.65 | 746.77 | 92.09 | 107.61 | 282.69 | 0.00 |
| V1 · dd438d16 | 530.30 | 341.33 | 562.18 | 74.06 | 106.94 | 272.86 | 3.50 |
| V2 · e0bf3bd8 | 562.10 | 384.66 | 821.55 | 89.84 | 107.39 | 288.44 | 0.00 |
| V3 before · 9ef48bba | 548.90 | 395.45 | 669.28 | 89.74 | 106.92 | 280.30 | 0.00 |
| V3 UI fixes · 77e488a6 | 560.80 | 342.99 | 878.44 | 75.24 | 106.78 | 273.80 | 13.00 |
| V3 latest · 4cbcdad6 | 555.00 | 340.77 | 756.61 | 75.42 | 107.12 | 274.02 | 14.00 |

### 50,000 rows

| Revision | Window | CPU | Energy | Footprint | RSS | Peak | Host GPU |
|---|---:|---:|---:|---:|---:|---:|---:|
| main · 39f8f630 | 530.30 | 2403.00 | 8150.19 | 154.03 | 224.70 | 411.91 | 10.00 |
| #168 · acd017d2 | 561.60 | 603.33 | 1584.33 | 193.99 | 221.53 | 388.70 | 15.00 |
| V1 · dd438d16 | 566.80 | 574.47 | 1810.69 | 214.92 | 244.30 | 411.47 | 15.00 |
| V2 · e0bf3bd8 | 574.40 | 646.42 | 1751.40 | 228.02 | 243.72 | 418.55 | 12.00 |
| V3 before · 9ef48bba | 458.10 | 613.37 | 1557.82 | 229.33 | 245.06 | 428.27 | 0.00 |
| V3 UI fixes · 77e488a6 | 564.50 | 612.55 | 1440.47 | 226.45 | 242.47 | 425.09 | 7.00 |
| V3 latest · 4cbcdad6 | 534.60 | 627.22 | 1545.49 | 227.88 | 243.11 | 418.66 | 0.00 |

### What changed

Moving from main to the #168 parent already accounted for the largest redraw reduction. At 50k the P95 scroll fell from 34.21 to 4.36 ms before V1. Selection subsequently fell from 11.56 ms in V2 to 4.46 in the V3 control. The latest 5.47 ms remains substantially faster than V2, but is slower than that control. Across the hardening interval, V3 initial work moved from 20.24 to 19.13 ms, filtering from 21.64 to 20.73 ms, P95 scroll from 4.34 to 4.43 ms and unchanged redraw from 2.22 to 2.76 ms. These small changes need more repetitions before attributing a speedup or regression.

The latest 50k run retained 227.88 MiB of physical footprint after switching filters and rebuilding selection. That exceeds the proposed 200 MiB, even though the previously measured untouched windows were below it. Main retained 154.03 MiB but spent 2,403 ms of CPU versus 627 ms in the current workload. The different memory and CPU behavior across releases cannot be attributed solely to having four designs. The next experiment isolates one part of that question.

## Isolating the layout registry

Two additional opt-in qualification binaries used the same source, dependencies, Harbor design, private profile, ten rows and 1440 × 900 hidden 2× window. The only driver difference was registering Harbor alone or retaining all four entries in the static registry. Other layout code could still be linked. This measures runtime registration overhead. Removing all other implementations or adding customization support to a different codebase could have a different cost.

Five blocks alternated forward and reverse order. Each launched all three cases independently, waited five seconds, sampled the process, then forced 60 draws. The third case is the four-entry build with compact density, a soft reversed gradient, the sidebar collapsed and age and ports hidden. [Paired measurements](results/registry.csv) use process totals before forced draws. Opening includes launch, initialization and the first snapshot window. The two first-launch outliers of 1.48 and 1.49 s remain in the data.

| Median | Open ms | Draw P50 ms | Draw P95 ms | Footprint MiB | RSS MiB | CPU ms | Energy mJ |
|---|---:|---:|---:|---:|---:|---:|---:|
| Harbor only | 320.23 | 1.607 | 2.933 | 77.782 | 99.547 | 193.50 | 661.75 |
| Four registered | 316.30 | 1.594 | 3.400 | 77.688 | 99.375 | 194.38 | 665.89 |
| Four, custom controls | 320.36 | 1.528 | 2.924 | 76.016 | 97.641 | 193.50 | 654.91 |

The median **paired** four-minus-one differences were −0.078 MiB physical (range −0.329 to +0.203), −0.023 ms median draw (−0.076 to +0.072), −4.18 ms launch (−7.73 to +7.84), +1.39 ms CPU (−2.05 to +10.26) and +5.79 mJ (−14.81 to +34.70). Median paired P95 changed by −0.704 ms, ranging from −0.867 to +1.803 ms. The sign can differ from subtracting two medians. There is no consistent runtime penalty at this resolution. Binary size differed by 3,104 bytes.

The selected customization changed median paired footprint by −1.796 MiB and median draw by −0.046 ms. It draws fewer columns, so these results apply only to that configuration. They cannot quantify the cost of every possible preference combination. Separate repeated layout cycling added about 0.05 MiB of live Rust allocation. See [retention measurements](memory.md).

## Real application entry points

Each executable also opened twice under the stopped-owner harness, forward then reverse, with a fresh profile each time. A private owner supplied the same completed setup state, rejected any Start request and counted both RPCs and activation socket connections. The shared launch path requested 1280 × 800. An independent process watched the window server. After five seconds of settling, the harness sampled for about seven seconds, extended to twenty in the additional default-application runs. [Raw launch records](results/stopped.csv) use `post` for the latest preview entry point at `4cbcdad6` and `default` for its non-preview counterpart.

| Entry point | First / second window, ms | Final footprint, MiB | CPU % over samples | Start requests per launch |
|---|---:|---:|---:|---:|
| main | 1575 / 780 | 120.45 / 121.41 | 0.016 / 0.425 | 1 / 1 |
| #168 | 1217 / 808 | 121.38 / 120.52 | 1.337 / 0.021 | 1 / 1 |
| V1 | 1317 / 857 | 73.95 / 72.20 | 0.019 / 0.014 | 1 / 1 |
| V2 | 1217 / 770 | 72.50 / 72.88 | 0.019 / 0.015 | 1 / 1 |
| V3 control | 1236 / 955 | 91.95 / 75.69 | 0.022 / 0.017 | 1 / 1 |
| Latest preview | 1940 / 554 | 91.52 / 76.45 | 0.010 / 0.025 | 0 / 0 |
| Latest default | 1734 / 530 | 120.17 / 119.38 | 0.078 / 0.110 | 0 / 0 |

The latest preview had the slowest first launch and a faster repeat than its V3 control. First-execution checks and OS caches were uncontrolled. Two observations cannot establish a startup improvement. The older rows failed the current passive-launch contract as expected. The corrected builds made zero Start or Restart requests and two settings reads instead of three. No run touched a real activation socket. The test measures startup, steady state, and process teardown between launches. It does not qualify every historical UI against repeated in-process window reopen or settings navigation.
