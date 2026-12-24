# Native desktop review

The review used release builds of the Apple silicon [GPUI fixture](../../../../crates/marsa-gui/tests/native_desktop.rs) with `qualification,design-preview`. Each launch used synthetic resources, an isolated home and a disposable socket path. This tests the actual views and their input handlers. Live Docker behavior and VoiceOver require separate checks.

[Follow-up inspection](interaction.md) covers the revised confirmation label, recovery text, history disclosure and log anchor. A second local comparison at `target/qualification/hardening/continuation/review/index.html` preserves the earlier package and adds real-engine captures.

## What changed

Open either image for its original dimensions. The eight lossless WebP files here have the same decoded RGBA pixels as their source captures.

| Native scene | Before · 9ef48bba | After · M6-17 |
|---|---|---|
| Harbor, English light | [![Overview showing nine classified containers out of ten](captures/before-harbor-overview-en-light.webp)](captures/before-harbor-overview-en-light.webp) | [![Overview including one restarting container](captures/final-harbor-overview-en-light.webp)](captures/final-harbor-overview-en-light.webp) |
| Reports, Arabic dark | [![Report with an English restarting label](captures/before-Reports-ar-dark.webp)](captures/before-Reports-ar-dark.webp) | [![Localized report rows and inset scrolling](captures/final-Reports-ar-dark.webp)](captures/final-Reports-ar-dark.webp) |
| Command palette, Arabic light | [![English prompt left by the previous fixture](captures/before-palette-ar-light.webp)](captures/before-palette-ar-light.webp) | [![Reopened palette with an Arabic prompt](captures/final-palette-ar-light.webp)](captures/final-palette-ar-light.webp) |
| Stopped Tide engine, Arabic light | [![Colour ray beside a stopped status](captures/before-tide-overview-stopped-ar-light.webp)](captures/before-tide-overview-stopped-ar-light.webp) | [![Grey ray with upright wordmark and stopped text](captures/final-tide-overview-stopped-ar-light.webp)](captures/final-tide-overview-stopped-ar-light.webp) |

1. **Baseline.** On Harbor, six running, two stopped and one paused failed to account for the tenth container. The extra local ray near the environment name competed with the navigation brand. The command palette retained the preceding language in the gallery. This was a fixture isolation bug. Reports showed raw lifecycle text in an Arabic window.
2. **Second pass.** Reopening the palette in each variant restored its localized prompt. The four Overview compositions in `b48a2245` accounted for the restarting workload. At 960 × 600, Lagoon wrapped its health count without obscuring the inventory. The new Harbor partial sample exposed unequal CPU and memory coverage with charts hidden. The final version also distinguishes resources outside the sample. Missing measurements display dashes.
3. **Independent check and rebuild.** A first virtualized Reports candidate compressed rows to their intrinsic width and let the scrollbar cover Arabic labels. Full-width rows with logical end padding fixed both. All four variants were recaptured. The stopped Tide engine still had a colour ray in the centre. A further rebuild verified the correction in `d51d79ea`. Stopped Harbor, Studio, Tide and Lagoon notification views now agree on the grey local ray. The heading, editable environment name and status remain readable independently.

Manual review sampled 2× originals, contact sheets and recordings alongside [native input assertions](../../../../crates/marsa-gui/src/desktop/review.rs).

| Area | What to inspect in the local viewer |
|---|---|
| Navigation and inventory | Harbor keeps state filters above the table, Studio keeps state chips, Lagoon retains the wide inventory rail, and Tide keeps its horizontal navigation. At minimum width, labels yield to icons, images stack under names, and Cards keep two columns. Long values use ellipses. Arabic mirrors the shell while ports, image tags and identifiers retain technical order. |
| Other resources | Under **Other fixtures**, compare Images, Volumes, Networks, Compose, Machine, Disk, Activity, Reports and Settings. The Settings inspector saves space for its Apply and Cancel actions. The engine picker identifies the selected and unavailable engines separately. |
| Inputs and overlays | Search focus has a visible outline. Hover, checked rows, hidden selections and pending actions remain distinct. Inspect the context menu, new-container dialog, confirmation, style menu, large-text appearance inspector, folded Overview and onboarding previews. Keyboard and pointer dispatch exercise search edges, navigation toggles, layout selection, inspector cancellation, notification filtering and dismissal. |
| Exceptional states | Empty, loading and offline have distinct explanations. Notification cases include stopped, failed, empty, grouped commands and warnings. In Studio's small Arabic window the event times remain readable beside the names and the Activity action stays visible. |

**Limits.** The generic container action failure toast gives little recovery guidance. Disabled actions in confirmation are faint. Some long resource names require opening details. A scroll viewport can show part of the next row. The available checks do not establish exhaustive tooltip behavior, focus order, assistive technology support, system increased contrast or WCAG conformance.

## Reports rendering

The baseline rebuilt and sorted the report, prepared the clipboard and created every row on each forced draw. [The implementation](../../../../crates/marsa-gui/src/screens/system/settings/external_docker/observations.rs) in `c4f228f9` retains one sorted projection for the active report. It borrows container summaries, keys reuse on the immutable inventory identity, epoch and resource counts, and releases the result on route or environment changes. External reports sort on publication. GPUI builds viewport rows and measurements. The summary stays visible while rows scroll. Copy still serializes the complete sorted list with Docker state codes on demand.

[Raw observations](results/reports.csv) cover three fresh processes per build in baseline/candidate, candidate/baseline, baseline/candidate order. Each generated 1,000 containers and 1,000 images in an English light Harbor window at 1440 × 900 and 2×. Step zero measures the first forced Reports draw after navigation. Each process then forced ten unchanged draws. The [probe](../../../../crates/marsa-gui/src/desktop/review/hardening.rs) times synchronous refresh, draw and arena cleanup. It excludes snapshot readback and cannot measure GPU presentation or user-perceived latency.

| Measurement | Baseline | Candidate | Change |
|---|---:|---:|---:|
| Rows built per draw | 1,000 | 12 | −988 (−98.8%) |
| First draw median, 3 samples | 35.853 ms | 3.523 ms | −32.330 ms (−90.17%) |
| Repeat P50, 30 samples | 6.535 ms | 0.455 ms | −6.080 ms (−93.04%) |
| Repeat P95 | 7.390 ms | 0.598 ms | −6.792 ms (−91.91%) |
| Repeat P99 and maximum | 7.444 ms | 0.644 ms | −6.800 ms (−91.35%) |

Nearest-rank percentiles include every repeat. Per-process repeat medians ranged from 6.186 to 6.799 ms before and 0.450 to 0.468 ms after. These short runs share a development host. The first projection still scales with inventory size, and a large clipboard request can still take time. No live network polling was timed. SHA-256 prefixes for the instrumented executables were `fe91071472853222` and `8701f4fe46231758`. The candidate was built in the working tree before the implementation commit.

## Offline evidence and reproduction

Open `target/qualification/hardening/review/index.html` directly. Choose a workspace, Overview, Table or Cards, a window size and a language and theme. Choose **Other fixtures** for resource and dialog captures. Select a PNG to open the full-resolution file. The regular gallery has 836 baseline, 840 second-pass and 840 final images. The partial sample was added after baseline. The viewer explicitly marks this missing comparison.

The **Window** selector adds 672 captures across both builds, four layouts, three views, four language and theme combinations and seven logical sizes. The [main window minimum](../../../../crates/marsa-ui/src/platform/mod.rs) is 960 × 600. Other sizes are 1024 × 768, 1280 × 800, 1440 × 900, 1728 × 1117, 1920 × 1080 and 2560 × 1440. The existing centred gallery clamped larger requests to the available 1728 × 1010 points. A size assertion caught this. Dedicated hidden windows now request explicit bounds, and the fixture asserts both backing dimensions, the selected design and the active view. The viewer labels all captures by measured dimensions. Larger windows were rendered offscreen.

The two 38-second recordings (`tour.mp4`, `retour.mp4`) show a scripted 29-step native workflow spanning onboarding, search, hidden selection, layout changes, Cards, appearance, Apply and Escape. The candidate restarted under the same disposable profile without language, layout or theme overrides. Compare `restored.png` with the end of the second tour. Studio, Arabic, dark appearance, Ocean, compact rows, collapsed labels and the reversed soft gradient persisted. The 9-second `controls.mp4` shows ⌘B twice, ⌥⌘A, Escape, ⌥⌘S and Escape. The recordings sample only the fixture window with no audio. Five-frame-per-second playback and variable capture intervals make these unsuitable for timing. The size matrix and candidate recordings preceded the final stopped-artwork correction. Their fixtures have a ready engine.

The [packager](../../../../tests/bench/hardening-review.py) checked PNG structure and dimensions and decoded each recording with FFmpeg. An independent pass fully decoded all 3,189 PNGs, including the restored window. Rapid selection initially closed the browser during validation. The viewer now skips superseded image requests. A fresh offline browser completed all 6,048 selection combinations, resolved all 3,192 media links and displayed samples at 375, 1280 and 1440 pixels without external requests.

Use the [native test build](../../../../tests/bench/README.md#native-desktop) with both features. In a detached control checkout at `9ef48bba`, apply the [measurement patch](../../../../tests/bench/hardening-control.patch) for Reports, then the [viewport patch](../../../../tests/bench/hardening-size-control.patch) for the dedicated size runs. Use the unpatched candidate checkout for the second build. Set `fixture` to the absolute path to each copied executable and `side` to `before` or `after`.

```sh
set -eu
out="$PWD/target/qualification/replay"
home="$(mktemp -d /tmp/marsa-review.XXXXXX)"
mkdir -p "$out"
mkdir "$out/$side"
env -i HOME="$home" PATH=/usr/bin:/bin DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_REVIEW=gallery MARSA_CAPTURE_DIR="$out/$side" "$fixture"
for size in 960x600 1024x768 1280x800 1440x900 1728x1117 1920x1080 2560x1440
do
  mkdir -p "$out/fit-$side/$size"
  env -i HOME="$home" PATH=/usr/bin:/bin DOCKER_HOST="unix://$home/docker.sock" \
    MARSA_REVIEW=gallery MARSA_REVIEW_SIZE="$size" \
    MARSA_CAPTURE_DIR="$out/fit-$side/$size" "$fixture"
done
env -i HOME="$home" PATH=/usr/bin:/bin DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_REVIEW=redraw MARSA_REVIEW_REPORTS=1 MARSA_REVIEW_LARGE=1 \
  MARSA_REVIEW_DESIGN=harbor MARSA_REVIEW_VARIANT=en-light \
  MARSA_CAPTURE_DIR="$home" "$fixture"
```

After both runs, use `python3 -B tests/bench/hardening-review.py target/qualification/replay`. The generator takes `final/` in preference to `after/` when present, supports an optional `round2/` and keeps the original V3 comparison intact. For a separate recorded session use `MARSA_REVIEW=interactive`, a new `MARSA_REVIEW_PROFILE` under the disposable home and `MARSA_REVIEW_TOUR=1` or `controls`. Record only the synthetic window. The gallery never records the desktop.

The candidate probe requires at least one and fewer than 40 rows per draw. The baseline lacked this bound. Run the projection, localization and clipboard regression with the following command.

```sh
cargo test --locked -p marsa-gui --features qualification,design-preview --lib \
  reports_reuse_one_sorted_projection_until_the_inventory_changes
```

## Resource table replay

The first virtualized Volumes prototype drew narrow rows with only a chevron. A click in the body failed. Explicit full width fixed the cells and their hit target. The final probe scrolls to the end, then dispatches a real GPUI click and requires an open detail on Volumes, Networks and Compose. The [additional 64 captures](benchmarks.md#dedicated-resource-pages) cover four resource routes in all 16 layout, theme and language combinations. Sampled screenshots show column labels aligned with the displayed values and the scrollbar at the logical end. The ordinary gallery also reran. Of 836 files, 832 matched the preceding replay byte for byte. Four environment settings images include different temporary socket paths. Focus traversal across rows outside the current viewport remains unverified.
