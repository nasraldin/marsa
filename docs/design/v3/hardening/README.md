# M6-17 · Desktop hardening review

**Hardening remains open.** The isolated preview can be reviewed for engineering findings. Approval for performance, stability and progression remains outstanding. The existing [Draft #170](https://github.com/nasraldin/marsa/pull/170) targets `task/M4-29-runtime-contract` from [#168](https://github.com/nasraldin/marsa/pull/168). The four designs remain opt-in. No new page, engine, design, dependency or background service was added. The work does not approve M6-18, a production default or a rollout.

Start with the [native visual comparison](visual-review.md) and [findings register](findings.md). On the test Mac, open `target/qualification/hardening/review/index.html`. The package includes the native before/after images, the corrective pass, seven precise window sizes and three recordings. [Reproduction](reproduction.md) lists commands and identifies each tested binary.

## Continuation after the first review

The follow-up began at `102371ee8080b61dc6528966038c9b9cbb4bbb7b`. The [updated findings](findings.md) and [remaining risks](remaining-risks.md) supersede earlier status labels. The earlier measurements below are preserved. No new milestone, production rollout or change to #168.

| Review question | Current evidence |
|---|---|
| How much does the architecture cost? | [Six historical UIs, current client replay and isolated layout registry](historical-ui.md) |
| What remained allocated? | [Process accounting, allocation probes and repeated combined runs](memory.md) |
| Is scrolling responsive and does the result reach the display? | [Projection, input, visibility, presentation and accessibility](interaction.md) |
| Does it work with real Docker? | [Two disposable engines, lifecycle, coverage and recovery](live-engine.md) |
| Is the build reproducible? | [Narrowly scoped guest lock maintenance](guest-pins.md) and exact head checks on the Draft |
| Has the latest build finished its soak? | [Separate run requirements and last earlier checkpoint](endurance.md#continuation-at-the-reviewed-head) |

On this Mac, open `target/qualification/hardening/continuation/review/index.html` for the follow-up native captures. It links back to the complete original review and recordings. The [reproduction notes](reproduction.md) distinguish committed fixtures, machine-readable results and out-of-tree diagnostic probes.

The current code at `4cbcdad6` passed 671 locked workspace tests with 48 ignored and 223 client / preview library tests with 7 ignored. These suites overlap. The workspace check, formatting, default and preview Clippy with warnings denied also passed. The native coverage remains Apple silicon macOS. Linux ran the real arm64 Docker workload and portable CI. Linux and Windows desktop rendering, input, energy and accessibility remain unqualified.

## First pass through 102371ee

### Audit scope

The starting head matched the requested revision `9ef48bbab06c7a696232b7b816d03fb6b90bcd5e` exactly. The base was `acd017d2a4734020a835a51ad7fcb676f7b6ca06`, 45 commits behind the head and none unique to the base. There were no intervening commits or review comments to reconcile. The clean review worktree fast-forwarded to the remote head. The detached control and separate output directories protect the earlier [V1](../../performance.md), [V2](../../v2/README.md) and [V3](../README.md) evidence. Release application entry points, service-free fixtures and temporary diagnostic builds have separate scopes.

| Area | Evidence | Decision |
|---|---|---|
| Application startup and reconnection | [Owner and demand socket matrices](engine-lifecycle.md) covering 17 default and 18 preview cases | Verified with synthetic owner. No unexpected guest activation. Daemon reconnection backs off. |
| Layout and rendering | [Ownership and invalidation diagrams](architecture.md), projection counters, entity and release assertions | Verified in the tested single workspace. A resource revision can still cause a full projection. |
| Overview, health and alerts | [Coverage and event rules](architecture.md), signed-off asset sources, bounded event tests | Verified on fixtures. First 48 eligible identities in listing order can miss heavier workloads. Real delivery pending. |
| Localization and appearance | [Three review rounds](visual-review.md), 672 matched viewport captures and a profile relaunch | English and Arabic, light and dark inspected. Persistence verified on a synthetic profile. No visual approval implied. |
| Accessibility | Keyboard commands, command labels, confirmation, semantic contrast checks, RTL and narrow layouts | Partial. VoiceOver, increased contrast, full focus order, AX minimization and arbitrary custom combinations remain open. |
| Scroll and input | [Timing distributions](benchmarks.md), 90 frames per 50k layout/view on each build | 5 ms CPU draw budget met on the standard dataset. Mixed Tide Cards exceeded it twice. End-to-end display latency remains unmeasured. |
| Idle and memory | [Process counters, traces and retries](benchmarks.md) | Hidden CPU and isolated settled 50k footprint met the targets. Visible CPU, light footprint and retained growth need further work. |
| Stress and streams | [Accelerated results and staged runner](endurance.md) | Accelerated workload completed. Stage A completed and B is running on the intermediate fixture. Do not count suspended time or extrapolate the 72 h result. |
| External providers | Three configured local Unix endpoints absent on recheck | Blocked for real-engine validation. Current owner and pinned provider socket tests are simulated. |
| Release and CI | [Local commands](reproduction.md) and the exact commit checks linked from the Draft | See the PR for remote status. Earlier green runs cannot qualify a new head. |

### Local checks

On the resource follow-up at `6ddabcfb22cde71fd639b9d76fdc06d360f9a41d`, the locked workspace run reported **668 passed, 48 ignored**, and the combined client/GUI preview library run reported **220 passed, 7 ignored**. These overlap. Additional explicit runs passed the public HTTPS checkout and two isolated CLI/MCP acceptance cases. The original ignored totals are unchanged. Real virtualization, credentials, trust, signing and machine-specific prerequisites were not bypassed.

Formatting, locked check, workspace and preview Clippy with warnings denied, cargo-deny, release builds, native smoke and gallery, component snapshots, localization, contrast and dependency direction checks ran locally. The Apple silicon host also ran the VZ all-features lint, six guest provenance unit tests, brand tests, export verification and shell syntax and invalid-argument checks. The documentation check validated 70 Markdown files and rendered 43 Mermaid diagrams. The suite used installed Chrome after its isolated browser cache was absent. No dependency, upstream engine, generated artwork or approval boundary changed.

### Platform boundaries

| Platform | Compiled and tested locally | Native review and performance | Outstanding |
|---|---|---|---|
| Apple silicon macOS 27.3.1 | Workspace, default and opt-in GUI | 2× GPUI fixtures, real windows and PID counters | Live engine, true foreground stability, minimized and sleep/wake, hardware latency, complete accessibility and soak |
| Linux | No local runtime run | None | Check the actual Tier 1 Linux job on the Draft. A successful portable subset does not qualify desktop runtime, compositor, input, fonts, scales, sockets or accessibility. |
| Windows | No local build or runtime run | None | Native transport, platform integration, DPI, title bar, shortcuts, fonts, rendering and accessibility remain unverified. |

The changes use Rust collections, immutable snapshots, Tokio timers, existing transport checks and GPUI policy. AppKit visibility, macOS traces, private Unix fixtures and sandbox tooling are confined to qualification. No new OS-specific runtime path or claimed platform support. The existing [architecture decision](../../../15-decisions.md#d-045-retain-multiple-workspace-styles-in-the-isolated-preview) stands. No new external API assumption or decision change was required.

## Next gate

Review the native package and the open items in the register. Keep the Draft isolated until the owner decides the visual direction and the remaining stability and integration evidence is reviewed. Preserve the running test binary, existing checkpoints and evidence directories. No merge or release is part of this work.
