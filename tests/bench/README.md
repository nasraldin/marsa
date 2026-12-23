# Apple silicon release qualification

Run from the repository root in an unlocked, otherwise idle macOS 27 arm64 session with Xcode, the pinned Rust toolchain and protoc from [Tier 1](../../.github/scripts/install-ci-tools.sh). Use the same display, scale, AC power, appearance overrides, toolchain, data and guest for comparisons. Keep compilers, Instruments and VM tests out of timing passes. The [engineering report](../../docs/spikes/M4-29-apple-silicon.md) links measurements to their workloads and limitations.

## Native desktop

The opt-in test uses the pinned GPUI Mac platform, packaged fonts, production views and bounded producer queues. It injects synthetic summaries without opening Docker. The harness has its own main function. Build and copy the executable before switching branches. Use separate target directories for different checkouts.

```sh
set -eu
export MACOSX_DEPLOYMENT_TARGET=27.0
export PYTHONDONTWRITEBYTECODE=1
mkdir -p target/qualification
cargo test --release --locked -p marsa-gui --features qualification \
  --test native_desktop --no-run --message-format=json >target/qualification/build.jsonl
fixture="$(python3 -c 'import json,sys
rows=(json.loads(line) for line in sys.stdin)
paths=[r["executable"] for r in rows if r.get("target",{}).get("name")=="native_desktop" and r.get("executable")]
assert len(paths)==1
print(paths[0])' <target/qualification/build.jsonl)"
cp "$fixture" target/qualification/fixture
for n in 1 2 3; do
  python3 tests/bench/measure.py target/qualification/fixture "trial$n" --visible
done
python3 tests/bench/summarize.py target/qualification/trial[123]
mkdir -m 700 target/qualification/variants
env -i PATH=/usr/bin:/bin HOME="$PWD/target/qualification/variants" \
  MARSA_CAPTURE_DIR="$PWD/target/qualification/variants" MARSA_BENCH_VARIANTS=1 \
  target/qualification/fixture
```

For the separate selected-container comparison run the following command in place of the visible run. The baseline fixture was committed in `0c58855`. This case loads the selected set before step zero, then scrolls 30 times per screen. The `select` record measures construction of the synthetic selection from ordered keys. It excludes the checkbox event handler. The first draw includes the first membership check. Later draws assert that no selection scan runs.

```sh
for n in 1 2 3; do
  python3 tests/bench/measure.py target/qualification/fixture "bulk-trial$n" --bulk
done
python3 tests/bench/summarize.py target/qualification/bulk-trial[123]
```

Each label creates a fresh directory. The native fixture uses the current product accent. The December comparison binaries used the previous blue default. Use the commits named in the [report](../../docs/spikes/M4-29-apple-silicon.md) to repeat that comparison. The [Coral captures](results/2026-12-23-m3-max/variants-coral) are a separate visual check. Omit `--visible` to skip foreground activation, resizing, minimizing and restoring. Leave the window unobscured. A hidden run requests 1,120 × 720 logical pixels at 2×. Step zero warms each screen and saves a capture. Selection occurs before step one. Compare the four language and appearance combinations in the 1,000-row captures and the additional selected and wrapped variants. Pointer hover and scroll indicators may change pixels. Check actual text, clipping, order and focus.

- `frames.csv` uses integer microseconds. Frame records contain case, step, synchronous GPUI draw, scroll request to end of draw, synchronous texture readback and number of rows constructed. Only the first field after the step measures draw cost. Other records contain case and elapsed time, with an iteration before elapsed time for updates. Reopen latency starts before opening. Close records include the frame and a timer for the weak-entity check.
- `process.jsonl` samples the child about every 200 ms. RSS, physical footprint and disk I/O are bytes. CPU and energy are cumulative nanoseconds and nanojoules. The GPU gauge is host-wide. Missing gauges are null and unavailable counts are -1. Final samples may precede process exit. The sampler builds against the active Apple SDK.
- `visible.csv` reports the display interval, transitions and frame callback intervals. Treat timeouts as failures. An occluded or inactive window can have different pacing.
- `summarize.py` accepts plain files and the archived gzip files. The three blocks are process records, frame statistics and phase statistics. Nearest-rank percentiles pool draws, skip step zero except for reopen, exclude update iteration zero and exclude the first callback. A 60 Hz draw overrun is a CPU budget comparison.

For separate intrusive diagnostics run `python3 tests/bench/instrument.py target/qualification/fixture heap` and repeat with a new label and `--traces`. Heap sampling temporarily suspends only the child at the 50,000-item image selection and after closes 2, 51 and 81. Use `vmmap -summary` zone totals as approximate live allocations. Trace availability varies by Xcode and device. Retain traces locally. The exported XML can contain process paths and machine identifiers. Name the copied executable with a `native-` prefix for trace analysis. Use `python3 tests/bench/trace_summary.py target/qualification/LABEL` to export only launched process counts and the union of active GPU intervals. The time limit can terminate the launched fixture even on a successful recording. Inspect recording issues and require nonempty tables.

## Disposable Docker and VZ

Use a dedicated test account with no system Docker socket, no concurrent VZ launches, at least 16 GiB RAM, sufficient free space for a guest build and an active virtualization entitlement. Follow the [Tier 2 prerequisites](../../.github/workflows/tier2.yml) for guest assembly. Use a verified guest or run `cargo xtask guest all` first. Keep `image-rootfs.tar` from the same build. Do not point any variable at a personal Docker installation.

```sh
set -eu
export MACOSX_DEPLOYMENT_TARGET=27.0
export PYTHONDONTWRITEBYTECODE=1
unset DOCKER_CONTEXT DOCKER_HOST DOCKER_CONFIG DOCKER_TLS_VERIFY DOCKER_CERT_PATH BUILDX_BUILDER SSH_AUTH_SOCK
cargo build --locked --release -p marsad -p marsa-cli -p marsa-gui
bundle="$(cargo xtask fetch-upstream | sed -n 's/^Staged verified upstream binaries in //p')"
test -x "$bundle/bin/docker"
export MARSA_TEST_DOCKER="$bundle/bin/docker"
export MARSA_TEST_CLI="$PWD/target/release/marsa"
export MARSA_VZ_GUEST_DIR="$PWD/target/guest"
export MARSA_VZ_NETWORK_HELPER="$PWD/target/qualification/marsa-net-helper"
mkdir -p target/qualification
bash network-helper/build.sh "$MARSA_VZ_NETWORK_HELPER"
export PATH="$bundle/bin:$bundle/bin/cli-plugins:$PATH"
cargo test --locked --release -p marsad --test packaged_runtime -- \
  --ignored --nocapture --test-threads=1 packaged_bind_approval packaged_docker_starts_once \
  packaged_idle_stop packaged_daemon_preserves_volume packaged_docker_socket \
  packaged_factory_reset packaged_volume_downloads forwarding::local_
python3 tests/bench/soak.py --seconds 45 >target/qualification/smoke.jsonl
```

The harness ad hoc signs a fresh bundle, pins Docker 29.10.2 and builds a local BusyBox image. The daemon, GUI and CLI get a new private home. Only the CLI gets the private Docker endpoint. No existing context is selected or deleted. The daemon uses two vCPUs, 2 GiB memory, a 4 GiB disk, userspace networking and a 30-second idle timeout. Registry access is needed for the digest-pinned nginx image. Process discovery only attributes counters. Teardown signals only child handles and removes the temporary directory. Exit on an ambiguous worker or missing counter.

## 72-hour protocol

Run `python3 tests/bench/soak.py >target/qualification/soak.jsonl` with no duration override. The workload phase uses wall time. Three GUI starts precede it. A steady workload writes one log line per second with rotated logs and a CLI follower. Compose starts two services about every five minutes. The test checks DNS, HTTP forwarding, workload liveness and a volume marker, tears down the project, issues a label-restricted dangling-image prune and repeats the pinned pull every 12 cycles. This does not generate a large prunable dataset. A 30-second watch records separate process counters, clock gaps and changes in the network description without storing addresses.

On a dedicated runner arrange periodic real sleeps, wakes and network transitions outside the process. Keep an independent event log with times, guest clock offsets and connectivity checks. The script never changes the Mac's power or network state. A clock gap or changed network description alone proves neither a sleep nor successful recovery. At the end require a verified idle stop, GUI reconnection to a new daemon, no unexpected reactivation, zero remaining fixture processes, and return of the temporary disk space. Compare repeated like-for-like phases for sustained memory, subscription and descriptor growth. A zero exit without that evidence cannot close [M9-10](../../docs/plan/M9-hardening.md#m9-10-soak-test).

## Desktop design review

M6-17 uses the existing Apple silicon qualification entry point. The feature is off by default. From the repository root with the pinned tools installed, run any of the following.

```sh
./tests/bench/review.sh interactive en-light lagoon
./tests/bench/review.sh interactive ar-dark studio
./tests/bench/review.sh interactive en-light tide
./tests/bench/review.sh interactive ar-dark harbor
./tests/bench/review.sh onboarding en-light harbor
./tests/bench/review.sh gallery ar-dark
./tests/bench/review.sh bench en-light
```

Gallery writes all four variants under target/qualification and runs keyboard, pointer, selection, dismissal, focus and layout assertions. An explicit design chooses a style and starting language and theme. Omit it to reopen saved choices. Apply and display changes outside the editor use only `target/qualification/appearance-v3.json`. V2 is a read-only fallback. Escape discards live edits. ⌥⌘S selects a workspace. ⌥⌘A opens Appearance. Use ⌘B to toggle navigation labels.

[The V3 review](../../docs/design/v3/README.md) documents the comparison viewer, native recording, working sets and limitations. Use `python3 tests/bench/v3.py /path/to/preview target/qualification/matrix --heap` for repeated switching and the complete Table and Cards matrix. Use fresh output paths. Keep the Mac idle and run experiments separately from builds. Use `--design harbor --before-design studio` with the comparison script for the new composition. For historical controls, use the same qualification harness at V1 `dd438d16` and V2 `e0bf3bd8`. Never use live engine data.

### Optional live Overview review

Use `./tests/bench/review.sh live ar-dark harbor` for a separate desktop session with the external client. Set `DOCKER_HOST` to the existing local Unix socket to select it on discovery or choose an environment in the desktop. The launcher uses an isolated home, does not inherit registry credentials, disables registry update checks in this mode and does not attach to or launch the managed daemon. The saved display profile is shared with the interactive review. The environment selection stays in this session.

**Actions in live mode affect real Docker resources.** Use inventory, metrics and navigation for visual review. Keep live captures private. The gallery, onboarding, interactive and benchmark commands above stay on isolated fixtures. The synthetic gallery exercises all four styles in both languages and appearances, the stopped and monitoring-off paths, a narrow window, inventory filtering and reversible dashboard options.

To compare two builds, compile the native_desktop test with qualification alone for the control and add design-preview for the candidate. Copy the executable path reported by Cargo into a separate file for each build. Use the identical fixture shapes and invocation in [compare-review.py](compare-review.py).

```sh
MACOSX_DEPLOYMENT_TARGET=27.0 cargo test --release --locked -p marsa-gui --features qualification --test native_desktop --no-run
MACOSX_DEPLOYMENT_TARGET=27.0 cargo test --release --locked -p marsa-gui --features qualification,design-preview --test native_desktop --no-run
python3 tests/bench/compare-review.py /path/to/control /path/to/preview target/qualification/matched
```

The [design review](../../docs/design/README.md) records fixture boundaries. For idle sampling, run the interactive executable with MARSA_REVIEW_LARGE=1 and MARSA_REVIEW=interactive in a disposable home. Record only its PID using the existing measure.sample function. The optional MARSA_REVIEW_TOUR=1 variable scripts the review window when set directly on the isolated executable. Keep recordings local.
