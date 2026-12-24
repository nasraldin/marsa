# Reproduce M6-17 hardening

[Review index](README.md) · [Local engine cases](engine-lifecycle.md) · [Native galleries and videos](visual-review.md) · [Soak protocol and resume](endurance.md)

Use the pinned Rust toolchain, a graphical Apple silicon Mac, Xcode tools, Node, Python 3.12, the repository versions of protoc and cargo-deny, and the locked dependency graph. The existing script uses deployment target 27.0. Run from the repository root. Keep the existing evidence and use a new directory for every run. The interactive command uses the isolated V3 review profile. Omit the design argument to restore it on relaunch.

```sh
export MACOSX_DEPLOYMENT_TARGET=27.0
export PATH="$PWD/target/qualification/hardening/tools/bin:$PATH"
export PROTOC="$(command -v protoc)"
bash -n tests/bench/review.sh
./tests/bench/review.sh interactive ar-dark harbor
```

Select `en-light`, `en-dark`, `ar-light` or `ar-dark` and `harbor`, `lagoon`, `studio` or `tide`. Use `./tests/bench/review.sh onboarding en-light studio` to exercise setup. These commands run fixtures. Avoid the live mode for synthetic runs. Its actions can reach real resources. The first pass found no accessible configured Unix engine. The [follow-up](live-engine.md) used disposable endpoints in a separate VM.

## Local gates

```sh
cargo fmt --all --check
cargo check --workspace --locked
cargo xtask check
cargo xtask test
cargo clippy --locked -p marsa-gui -p marsa-client --all-targets --features marsa-gui/qualification,marsa-gui/design-preview -- -D warnings
cargo test --locked -p marsa-gui -p marsa-client --lib --features marsa-gui/qualification,marsa-gui/design-preview
cargo test --locked -p marsa-ui -p marsa-core
cargo test --locked -p marsa-client --lib tests_and_checks_out_a_public_https_branch -- --ignored
cargo build --locked -p marsa-cli -p marsa-mcp
MARSA_TEST_CLI="$PWD/target/debug/marsa" cargo test --locked -p marsad --lib typed_api::agents::cli_acceptance -- --ignored
cargo clippy --locked -p marsa-vm-vz --all-targets --all-features -- -D warnings
python3 -B -m unittest discover -s guest/provenance -p '*_test.py'
node --test xtask/docs-check/brand.test.mjs
node assets/brand/export.mjs --check
export PUPPETEER_EXECUTABLE_PATH="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
(cd xtask/docs-check && npm ci --ignore-scripts && npm test && npm run check)
```

The public HTTPS test uses the network. Do not run the remaining ignored tests wholesale. They include signed and packaged guests, SSH and TLS labs, private credential helpers, trust settings, Docker toolchains, host sleep and multi-machine tests. The ordinary workspace tests include native component rendering and snapshots. See [engine lifecycle](engine-lifecycle.md) for both release application builds and their isolated owner tests.

## Isolated candidate

```sh
set -eu
mkdir -p target/qualification
out="$(mktemp -d "$PWD/target/qualification/recheck.XXXXXX")"
cargo test --release --locked -p marsa-gui --features qualification,design-preview \
  --test native_desktop --no-run --message-format=json >"$out/build.jsonl"
fixture="$(python3 -c 'import json,sys
print(next(x["executable"] for x in map(json.loads,sys.stdin)
           if x.get("target",{}).get("name")=="native_desktop" and x.get("executable")))' <"$out/build.jsonl")"
cp "$fixture" "$out/native"
python3 -B tests/bench/hardening.py "$out/native" "$out/probe" redraw --trials 5
python3 -B tests/bench/hardening.py "$out/native" "$out/launch" launch --trials 100
python3 -B tests/bench/hardening.py "$out/native" "$out/settled" inventory
python3 -B tests/bench/hardening.py "$out/native" "$out/idle" harbor lagoon studio tide stopped minimize
python3 -B tests/bench/v3.py "$out/native" "$out/matrix" --trials 3 --heap
python3 -B tests/bench/measure.py "$out/native" "$(basename "$out" | tr . -)-resource"
python3 -B tests/bench/measure.py "$out/native" "$(basename "$out" | tr . -)-bulk" --bulk
python3 -B tests/bench/hardening-soak.py "$out/native" "$out/smoke" --through smoke
```

The sampler checks only children it launches. Idle cases may show windows. Visibility comes from NSRunningApplication. AX failure remains explicit. Matrix and stress reject incomplete checkpoints, missing releases and unexpected projections. Validate foreground activation separately. Use the [visual procedure](visual-review.md) to produce both review galleries and size matrices. The offline package on this Mac is under `target/qualification/hardening/review/index.html`. The previous review packages remain separate.

## Control and binary provenance

Build the unmodified control first, following the same locked release command above, in a fresh detached checkout. Apply the [control-only probe](../../../../tests/bench/hardening-control.patch) only in that checkout before compiling again for startup, Reports and forced redraws. The candidate assertion deliberately rejects the old scanner. For baseline redraw observations use direct execution in a scratch home. The second [size patch](../../../../tests/bench/hardening-size-control.patch) applies on top for exact hidden dimensions.

```sh
control="$(mktemp -d /tmp/marsa-control.XXXXXX)"
git worktree add --detach "$control" 9ef48bbab06c7a696232b7b816d03fb6b90bcd5e
# Build and save the unmodified control first.
git -C "$control" apply "$PWD/tests/bench/hardening-control.patch"
git -C "$control" apply "$PWD/tests/bench/hardening-size-control.patch"
# Rebuild inside the control checkout and assign its path to control_fixture.
home="$(mktemp -d /tmp/marsa-data.XXXXXX)"
env -i PATH=/usr/bin:/bin HOME="$home" DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_CAPTURE_DIR="$home" MARSA_REVIEW=redraw MARSA_REVIEW_LARGE=1 \
  MARSA_REVIEW_DESIGN=harbor MARSA_REVIEW_VARIANT=en-light "$control_fixture"
```

For paired timings alternate sides around `v3.trial` per case and reverse the layout/view list on the middle pass. Use `v3.group_windows` and `v3.matrix` unmodified. The executed local invocation scripts are `pairs.py` and `resume-pairs.py` beneath the hardening output. Their logs preserve checkpoint misses. `event-new.py` there extracted the production parser and types for the isolated chronological replay. The [regression](../../../../crates/marsa-client/src/docker/environment_report.rs) independently exercises embedded malformed and disordered input.

| Local binary in the hardening output | SHA-256 prefix | Purpose |
|---|---|---|
| `before.bin` | `a90f71d21777` | Unmodified control gallery and matrix |
| `probe-pre.bin` | `5d2e849f483a` | Control with traversal markers and input probe |
| `after.bin` | `707da046fd81` | Stress and timed run started before the final artwork and retry adjustments |
| `final.bin` | `7f32ed65e571` | Paired measurements and offline candidate gallery with local state art |
| `qualified.bin` | `63374f3dc35a` | Additional settled mode and bounded reconnect |
| `validated.bin` | `60d01845d4ed` | Final code at `a09589b7` including bounded ordered event parsing |

The event-parser replay ran launch, redraw, Reports, four smoke batches and 836 gallery variants. 831 images were byte-identical to the candidate gallery. Differences involved four environment settings captures with per-run temporary socket paths and a 2 × 3 pixel region in the Arabic light engine picker. The temporary paths make exact pixel comparison sensitive to the run. The long run retains its original executable and cannot be resumed with a rebuilt binary.

## Resource table verification

The follow-up `resource-full.bin` (SHA-256 prefix `38f13cab4d5d`) includes the dedicated page changes at `6ddabcfb`. Build the isolated candidate as above and set `fixture` to its copied executable. Each run below writes into a new temporary directory. Change the layout and variant to exercise the remaining combinations.

```sh
for count in 1000 50000
do
  home=$(mktemp -d /tmp/marsa-resources.XXXXXX)
  env -i HOME="$home" PATH=/usr/bin:/bin DOCKER_HOST="unix://$home/docker.sock" \
    MARSA_CAPTURE_DIR="$home" MARSA_RESOURCE_CAPTURES="$home" MARSA_REVIEW=redraw \
    MARSA_REVIEW_RESOURCES="$count" MARSA_REVIEW_LARGE=1 MARSA_REVIEW_DESIGN=harbor \
    MARSA_REVIEW_VARIANT=en-light "$fixture" >"$home/results.csv"
done
cargo test --locked -p marsa-gui --features qualification,design-preview --lib screens::resources
```

Omit `MARSA_RESOURCE_CAPTURES` to repeat the timing run without texture readback. The earlier gallery, retry, stress and scrolling measurements retain their original binary identities.

## Continuation probes on the review Mac

The earlier package is unchanged. Follow-up data are under `target/qualification/hardening/continuation` in the same review checkout. Start there with `review/index.html`. Committed tables in [results](results/history.csv) retain per-process and per-round measurements. The one-off launchers, copied source trees, native probes, VM configuration and traces remain local. Their paths, generated build records and platform-specific tool dependencies make the one-off scripts specific to this Mac. They are outside the product. Preserve the original directories when repeating any measurements.

| Evidence | Local files in the continuation directory | Method |
|---|---|---|
| Historical launches | `history-root`, `isolated.sh`, `build.py`, `common.rs`, `allversions.py`, `history/`, `timing.jsonl`, `latest-timing.jsonl`, `shell-orig.mjs`, `stopped-*` | Use the [exact revisions and hashes](results/builds.csv). Build each real entry point in its detached worktree. Compile only the temporary table driver against matching release libraries. |
| Registration | `ab.txt`, `architect.py`, `ab.jsonl`, `abc/`, `grid.log` | Compare Harbor alone against all four registered layouts on the same UI code. Never edit the actual registry for this test. |
| Rendering | `matrix.sh`, `paired-*.matrix`, `*-cards.matrix`, `drift-variants.log`, `anchor-variants.log` | Same hidden 2× fixture. Record action plus draw and a separate input-to-draw time. |
| Memory | `memory/`, `meter.m`, `meter.rs`, `diag.py`, `ablate.rs`, `repeat.py`, `glow.py`, `glow-*.foot` | Use the [isolation table](memory.md) and a fresh process per category, then multiple batches in one process. |
| Visibility | `idle.py`, `visibility/`, `states.py`, `sweeps/`, `motion-extra.m`, `settle.py`, `settle.log` | Use actual visibility and tagged events. Keep focus transitions and the uninstrumented controls separate. |
| Metal | `gpu.m`, `gpu.sh`, `metal2.py`, `presented/`, `analyze-gpu.py` | Capture submissions, GPU execution and presented times in an isolated copy of the Apple backend. |
| Disposable engines | `real2/`, `real4/`, `bell/`, `direct2.log`, `direct3.log`, `measure4.log`, `measure5.log`, `limited.jsonl`, `engine-stats.jsonl`, `clear.log` | The disposable VM has been removed. Reproduction requires a new isolated home and test resources. Never substitute an owner context for these endpoints. |

To rerun the native UI assertions without any engine, use a new output directory. This example builds the current checkout without overwriting saved binaries.

```sh
export MACOSX_DEPLOYMENT_TARGET=27.0
export PATH="$PWD/target/qualification/hardening/tools/bin:$PATH"
export PROTOC="$(command -v protoc)"
mkdir -p target/qualification
run=$(mktemp -d "$PWD/target/qualification/replay.XXXXXX")
cargo test --locked --release -p marsa-gui --features qualification,design-preview \
  --test native_desktop --no-run --message-format=json > "$run/build.jsonl"
fixture=$(python3 -c 'import json,sys
print(next(m["executable"] for m in map(json.loads,sys.stdin)
           if m.get("executable") and m["target"]["name"]=="native_desktop"))' < "$run/build.jsonl")
cp "$fixture" "$run/probe.bin"
home=$(mktemp -d /private/tmp/marsa-review.XXXXXX)
env -i PATH=/usr/bin:/bin HOME="$home" DOCKER_HOST="unix://$home/docker.sock" \
  MARSA_CAPTURE_DIR="$run" MARSA_BENCH_VARIANTS=1 "$run/probe.bin"
for layout in harbor lagoon studio tide; do
  for view in table cards; do
    env -i PATH=/usr/bin:/bin HOME="$home" DOCKER_HOST="unix://$home/docker.sock" \
      MARSA_REVIEW=matrix MARSA_REVIEW_DESIGN="$layout" MARSA_REVIEW_PHASE="$view" \
      MARSA_REVIEW_PROJECTIONS=1 "$run/probe.bin" > "$run/$layout-$view.matrix"
  done
done
```

The [endurance runner](endurance.md) creates a temporary home and owns the evidence directory. The caller supplies an immutable executable. Do not run additional timing workloads alongside a qualification run.
