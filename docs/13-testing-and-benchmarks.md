# 13 Testing and benchmarks

Marsa's promises are speed, compatibility and correctness in two languages. Each needs its own kind of test.

## Test pyramid

```mermaid
flowchart TB
    e2e["End-to-end on a real Mac<br/>install, update, uninstall, soak"]
    sys["System tests with a real VM<br/>boot, conformance, network, file sharing"]
    integ["Integration tests without a VM<br/>daemon with a fake backend, API, proxy, policy"]
    unit["Unit tests<br/>every crate"]
    static["Static checks<br/>fmt, clippy, deny, audit, locale completeness"]

    static --> unit --> integ --> sys --> e2e
```

| Level | Runs where | Runs when |
|---|---|---|
| Static checks | Hosted runner | Every push |
| Unit | Hosted runner | Every push |
| Integration (fake backend) | Hosted runner | Every push |
| System (real VM) | Apple silicon runner with virtualization | Manual dispatch on the protected default branch of the private validation repository |
| End-to-end and soak | Dedicated Mac | Nightly and before releases |

## The fake backend

`marsa-vm` ships a `FakeHypervisor` that implements the trait in memory: it simulates state transitions, a scripted agent on a loopback channel and failure injection (boot timeout, sudden exit, slow handshake). It lets the daemon's supervisor, API, proxy and policy engine be tested on any machine without virtualization. This is what makes most of the codebase testable in ordinary CI.

## Unit and integration tests

| Area | Must cover |
|---|---|
| Supervisor state machine | Every transition in [03](03-host-daemon.md#vm-lifecycle), including concurrent start requests, failure and retry |
| Docker proxy | Streaming bodies, connection upgrades (`attach`, `exec`, BuildKit), cancellation, transparent relay. Test bind decisions through the guest authorization plugin |
| Share allowlist | Canonicalisation, symlink escapes, protected paths, case differences |
| Policy engine | Every tier and tool in [10](10-mcp-server.md); grant expiry; denial paths |
| Settings | Validation, migration between versions, concurrent updates |
| Control protocol | Version negotiation, malformed and oversized messages |
| Port forwarder | TCP and UDP, bind conflicts, loopback versus LAN policy, teardown |
| Updater | Signature and hash verification with tampered inputs, rollback |
| i18n | Plural forms for Arabic, formatting, missing-key detection |
| Direction | Start and end resolution, icon mirroring rules, LTR isolation of technical text |

## System tests (real VM)

| Suite | Checks |
|---|---|
| Boot | VM reaches `Ready` within budget; boot stage timings recorded |
| Docker conformance | The checklist in [09](09-cli-and-docker-compat.md#compatibility-checklist), driven through the real `docker` CLI |
| Compose | A set of representative projects: web plus database, healthchecks, profiles, `watch` |
| Tool compatibility | Testcontainers suites in several languages; Dev Containers open and build |
| Networking | The matrix in [06](06-networking.md#test-matrix), with VPN and proxy simulated where possible |
| File sharing | Ownership, permissions, symlinks, change notifications, case behaviour |
| Storage | Space reclaim measured on the real image file; resize; unclean shutdown recovery |
| Lifecycle | Sleep and wake, network change, idle stop and restart on demand, daemon crash and recovery |
| Upgrade | Data disk from the previous release works with the new guest image |

## GUI tests

| Kind | Detail |
|---|---|
| Snapshot | Every component and screen rendered in four variants: English light, English dark, Arabic light, Arabic dark |
| Layout assertions | In right-to-left, start-aligned elements are on the right; directional icons are mirrored; technical text runs left-to-right |
| Interaction | Keyboard-only operation of every screen; command palette reaches every action |
| Text input | Typing, selection and deletion in Arabic and in mixed Arabic and English |
| Performance | Frame time while a log stream runs at high rate; memory after an hour of streaming |
| Accessibility | Focus order, labels exposed to the accessibility tree where the framework supports it |

A feature is not complete until its four-variant snapshots are reviewed and committed.

On macOS, run `cargo test --locked -p marsa-ui --test component_snapshots`.
It renders production gallery controls in a hidden native window at a fixed
viewport and scale using bundled fonts and Metal readback. Each fixture has
one reference for each locale and appearance under
[`crates/marsa-ui/tests/snapshots/`](../crates/marsa-ui/tests/snapshots/).
The suite also checks which edge starts the split view. The
`direction_render` target checks logical alignment, mirrored icons and
left-to-right technical spans.

The comparison allows a channel delta of eight and up to 32 additional
changed pixels per image for rasterization variance. A higher count or image
size mismatch fails the test and writes `expected.png`, `actual.png` and a
magenta-highlighted `diff.png` under `target/ui-snapshot-diffs`. Tier 1 macOS
uploads that directory when workspace tests fail.

To refresh references after an intentional change, run
`MARSA_UPDATE_SNAPSHOTS=1 cargo test --locked -p marsa-ui --test component_snapshots`
locally, then review the four variants before committing the images. New
screen fixtures can use the same capture and comparison helpers with their
own native render root.

### Desktop inventory and streaming stress

Run these checks with the pinned toolchain and protoc.

```sh
cargo test --locked -p marsa-gui --lib
cargo test --locked -p marsa-client --lib docker::overview::
cargo clippy --locked -p marsa-gui -p marsa-client --all-targets -- -D warnings
```

On Unix the [projection tests](../crates/marsa-gui/src/projection.rs) check 10,000 image and container associations and a fixed search over 1,000 batches of 100 lines. At most 8,000 lines are retained. At every batch compare the matched positions with a complete scan. The old scan examines 7,684,000 positions, compared with 100,000 predicate calls for the incremental scan. Count index rebasing, snapshot pointer copies and result allocation separately when profiling. The [store test](../crates/marsa-gui/src/store.rs) also checks 10,000 real image summaries for tag coverage, unchanged map identity and stale-result rejection. These fixtures do not launch Docker.

On Apple silicon use the native workspace tests and exercise English and Arabic with both light and dark appearances. Capture the following on a fixed display scale, power mode, hardware and release build. Record the engine payload size. If the response limit is reached, use in-memory fixtures for projection tests and report that limit separately.

1. Load 100, 1,000, 5,000, 10,000 and 50,000 synthetic containers and images. Include multiple tags, duplicate names on separate endpoints and stopped workloads. Check scrolling, keyboard navigation, sort changes, filtering, collapse, and selection beyond the viewport. Verify endpoint identity on every action without issuing destructive commands.
2. Profile a stationary list, rapid scroll and sustained updates. Count constructed row elements including measurement rows. Record p50/p95 frame time and input latency, missed frames, main-thread CPU, process footprint, GPU time and allocation peaks using Instruments. Separate data preparation from Metal work.
3. Pace an aggregate 1,000, 10,000, 50,000 and 100,000 lines per second. Follow one stream and then 32 streams with mixed Arabic, English, timestamps and ANSI colors. Exercise filtering, pause, eviction, resume, export, wrapping and switching endpoints. Repeat open and close. Check live tasks, memory and file descriptors return to a stable range. Compare the displayed matches with a full scan.
4. Run the [soak test](#soak-test) before claiming long-term stability. A headless Linux pass cannot validate the native GPUI views or GPU behavior.

Use the [release fixture and raw data format](../tests/bench/README.md) and [M4-29 report](spikes/M4-29-apple-silicon.md). Keep the initial draw separate from the 30 scroll draws per case. Report programmatic input to draw, synchronous readback and visible frame callback intervals independently. A callback gap can indicate missed opportunities. Only compositor evidence can establish dropped presentations. A shared GPU gauge includes unrelated work.

## Security tests

| Test | Expectation |
|---|---|
| Socket permissions | Another user cannot connect; modes are 0600 and 0700 |
| Allowlist escapes | Symlink, `..`, case-variant and hard-link tricks are refused |
| Protected paths | Cannot be shared directly or through a parent |
| Agent policy | Destroy-tier tools never run without approval; privilege flags refused |
| Untrusted output | Logs containing instruction-like text do not alter policy decisions |
| Update tampering | Modified manifest, wrong hash, unsigned bundle and downgrade are all rejected |
| Fuzzing | Guest control frames, settings and update manifest metadata have [scheduled fuzz targets](../fuzz/README.md). M9-15 adds the Docker create-request inspector. |
| Log redaction | Known secret patterns never appear in logs or diagnostics bundles |
| External review | An independent security review before the version 1 release |

## Benchmarks

**Proposed in [M11-01](plan/M11-performance.md).** The [xtask command](../xtask/src/main.rs) is pending. Run the packaged fixtures below where available and keep per-commit results on the same reference Mac.

### What is measured

| Benchmark | Metric | Target (from [01](01-vision-and-scope.md#success-measures)) |
|---|---|---|
| Cold start | Time from `marsad` start request to first container running | Under 3 s |
| Warm start | Time to run a container with the VM ready | Reported |
| GUI idle memory | Resident memory with the window open and idle | Under 100 MB |
| Daemon idle memory | Resident memory with the VM stopped | Under 30 MB |
| VM idle memory | Host memory attributed to the VM with no containers | Under 400 MB |
| Memory return | Host memory one minute after a 2 GiB workload ends | Returned to near idle |
| Bind-mount read | Throughput and small-file latency on a shared folder | Within 2x of native |
| Directory walk | Cold-cache `find` over a large shared tree | Reported; key `vz` versus `krun` measure |
| Data-disk I/O | Sequential and random read and write | Reported |
| Database import | Time to load a fixed dump | Reported; `vz` versus `krun` gate |
| Network throughput | Container to host and container to internet in each mode | Reported |
| Port forward latency | Added latency on a forwarded port | Reported |
| Build | Time to build a fixed multi-stage image, cold and warm cache | Reported |
| GUI log stream | Frame time and memory at a high log rate for one hour | No growth after warm-up |

### Comparisons

The release target is to publish the same benchmarks run against Docker Desktop and at least one other alternative on the same machine, with versions and method stated, so claims are reproducible. Numbers quoted from other projects during planning were self-reported and must be replaced by Marsa's own measurements.

### Backend gate

The `vz` versus `krun` decision uses the gate in [04](04-virtualization-macos.md#choosing-the-default-the-benchmark-gate).

See [runtime qualification](reference/runtime-qualification.md) for process boundaries, matched inputs and lifecycle measurements.

## Soak test

The [VZ harness](../tests/bench/soak.py) defaults to 72 hours. Follow the [runner instructions](../tests/bench/README.md) to arrange and record sleep, wake and network changes externally. A short smoke run validates the fixture only.

Run for 72 hours on a real Mac with periodic sleep and wake, network changes, a steady log stream, repeated Compose up and down, image pulls and prunes. Pass means no crash, no stuck state, no unbounded memory growth in `marsad`, the GUI or the VM, and all space reclaimed at the end.

## Definition of done for any task

1. Code, tests and docs updated together.
2. Static checks pass.
3. Unit and integration tests for the change exist and pass.
4. If it touches the VM, network, file sharing or storage: the relevant system suite passes on the virtualization runner.
5. If it touches the GUI: four-variant snapshots added or updated, keyboard path verified, strings present in both locales.
6. If it touches a security boundary: the matching security test exists.
7. Any statement labelled **Verify** that the task relied on has been checked and the doc updated with what was found.
