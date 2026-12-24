# 16 Risks and open questions

## Open questions for the project owner

These need a decision from a person. Agents must not decide them.

| # | Question | Recommendation | Blocks |
|---|---|---|---|
| Q-03 | Is the name "Marsa" clear to use? Trademark search in the software class, domain, GitHub organisation, crates.io, Homebrew names | Check before any public release | M10 |
| Q-04 | Who holds the Apple Developer Program account and the update signing key? | A project-owned account; the update key offline or hardware-backed | M10 |
| Q-09 | Business model and governance (contributions, CLA or DCO, security contact)? | DCO, a `SECURITY.md` contact | First public release |

## Resolved owner questions

| # | Decision | Recorded in |
|---|---|---|
| Q-01 | MIT licence | [D-022](15-decisions.md#d-022-licence-marsa-under-mit) |
| Q-06 | The project owner will review the Arabic desktop and glossary. The review remains part of M7-14. | [D-035](15-decisions.md#d-035-the-project-owner-reviews-arabic-terminology) |
| Q-07 | Bind published ports to loopback by default. LAN access requires explicit opt-in. | [D-038](15-decisions.md#d-038-bind-published-ports-to-loopback-by-default) |
| Q-08 | Offer the optional Docker socket link in Settings only. | [D-036](15-decisions.md#d-036-offer-the-optional-docker-socket-link-in-settings) |
| Q-10 | Add opt-in crash reporting, off by default. | [D-037](15-decisions.md#d-037-offer-opt-in-crash-reporting) |

## Resolved platform and runner questions

| # | Finding |
|---|---|
| Q-02 | The owner selected macOS 27 as the minimum supported version on 2026-11-21. |
| Q-05 | The owner selected their current Apple silicon Mac as the planned Tier 2 host on 2026-11-21. Registration is pending. See the [runner setup](12-build-release-update.md#tier-2-runner-setup). |
| V-01 | The original macOS spike reproduced incorrect caret and click placement. The [M6-15 rerun](reference/gpui-upgrade.md) passed the Arabic single-line caret and click checks. The other four criteria passed. See the [M1-01 report](spikes/M1-01-gpui-rtl.md). |
| V-08 | A standard user on macOS 27.2.1 received `EACCES` on tested TCP and UDP loopback ports below 1024. Port 1024 succeeded for IPv4 and IPv6. See the [bind qualification](06-networking.md#macos-loopback-port-privilege). |
| V-13 | GitHub-hosted Apple silicon runners do not support nested virtualization. Tier 2 requires separate hardware. Verified on 2026-11-21 against [GitHub's runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners#limitations-for-arm64-macos-runners). |
| V-16 | Verified identical SIL Open Font License 1.1 notices and exact release provenance for seven native IBM Plex font files. See the [font asset record](../assets/fonts/README.md). |

## Technical unknowns to verify

Each is labelled **Verify** where it appears in the design docs. The owning task must resolve it and update the doc.

| # | Unknown | Where | Resolved by |
|---|---|---|---|
| V-11 | GPUI adapter and [preview controls](design/v3/README.md#accessibility-and-direction) verified on macOS. Verify product VoiceOver and editor workflows | [08](08-gui.md) | M6-08 |

### Verified findings

| # | Finding | Evidence |
|---|---|---|
| V-02 | Both bridges booted the same stock Linux fixture and delivered start, vsock and shutdown callbacks. M1-02 recommends the Rust bindings for gate G2. | [M1-02](spikes/M1-02-vz-binding.md) |
| V-03 | All planned VZ device and lifecycle classes are available by macOS 12. The full configuration booted on macOS 27.2.1 with a 27.0 deployment target and the virtualization entitlement. | [Availability and boot results](spikes/M1-02-vz-binding.md#verified-class-availability) |
| V-04 | A 2.5 GiB balloon successfully inflated in the Linux guest after a 2 GiB workload on macOS 27.2.1. The VZ worker physical footprint did not fall over 25 seconds. Idle stop ended the worker and helper, leaving the idle daemon. | [M9-04 VZ measurements](spikes/M9-04-memory.md) |
| V-05 | `fstrim` returned approximately 4 GiB of sparse RAW allocation to APFS in each VZ cache mode on macOS 27.2.1. M9-03 verifies the product cleanup path. | [Allocated byte measurements](spikes/M1-03-disk-reclaim.md#measured-allocated-bytes) |
| V-06 | Scoped Compose Watch delivered native Linux notifications and Hugo LiveReload after regular and atomic Mac saves. Direct Apple virtiofs exposed updated contents without host-origin inotify. A container running as UID/GID 12345 created a host file owned by the Mac user. | [File sharing and hot reload](07-file-sharing-and-storage.md#correctness-requirements), [M4-19](plan/M4-docker-integration.md#m4-19-qualify-host-edits-in-a-container-development-server) |
| V-07 | On macOS 27.2.1 the packaged daemon booted native NAT with the virtualization entitlement. The same daemon booted the user-space helper over a connected datagram socket through the file-handle attachment. Both carried real container traffic. | [Network modes](06-networking.md#network-modes), [packaged qualification](spikes/apple-silicon-reverification.md) |
| V-09 | Libkrun 1.19.8 booted the stock Marsa kernel and image on macOS 27.2.1. Its documented virtiofs isolation is insufficient without a separate host boundary. | [M11-02](spikes/M11-02-libkrun.md) |
| V-10 | GPUI Component 1.1.0 uses rust-i18n 4.2.4 and exposes runtime locale selection. Its English and Arabic catalogs coexist with Fluent. Marsa installs a namespaced Arabic component extension. The build checks keys and placeholders against English. | [Internationalisation](08-gui.md#internationalisation), [pinned component locale API](https://github.com/longbridge/gpui-kit/blob/69b14e8f8481e4e675b179c38dfff33e29b304f5/crates/component/src/lib.rs#L173-L180) |
| V-12 | Docker CLI, Buildx, Dev Containers and current Testcontainers for Python support contexts. The verified Java, Node.js and Go Testcontainers discovery paths take an explicit Docker host. JetBrains supports a custom Unix endpoint. | [Client discovery](09-cli-and-docker-compat.md#client-discovery) |
| V-14 | macOS 13 introduced `SMAppService` for bundle-relative per-user LaunchAgents. A 27.0-targeted daemon registered, restarted after SIGKILL and unregistered on macOS 27.2.1. | [Process supervision and signed smoke test](03-host-daemon.md#process-supervision) |
| V-15 | Docker Engine 29.10.0 build `06db173` uses Alpine's `iptables` and `ip6tables` commands for the selected bridge firewall backend. `iproute2-minimal` supplies the `ip` command for guest setup. | [Pinned engine source and Alpine packaging](05-guest-image.md#root-filesystem-contents) |
| V-17 | Linux 7.3.5 mounted the compressed EROFS image from Alpine 3.24’s formatter as a read-only root filesystem on VZ. | [D-026 and boot reproduction](15-decisions.md#d-026-use-erofs-for-the-guest-root-filesystem) |

## Risk register

| # | Risk | Likelihood | Impact | Mitigation | Owner milestone |
|---|---|---|---|---|---|
| R-01 | GPUI integration cannot deliver correct Arabic and right-to-left | Medium | High | Build direction into the component layer and qualify the native editor in M6-08 ([D-023](15-decisions.md#d-023-choose-gpui-for-the-desktop)) | M6 |
| R-02 | GPUI API churn breaks the build on upgrade | High | Medium | Pin GPUI and gpui-component revisions; upgrade in dedicated tasks; keep Marsa's wrapper layer thin and central | M6 |
| R-03 | Memory is not returned to macOS under `vz` | Medium | Medium | Idle stop as the dependable mechanism; VZ balloon measured separately in M9-04, with `krun` evaluated as the longer-term option | M9, M11 |
| R-04 | File sharing is too slow or semantically off for real projects | Medium | High | Benchmarks and a compatibility suite early (M4); guidance for named volumes; `krun` evaluation | M4, M11 |
| R-05 | Corporate networks break pulls and builds | High | High | Automatic user-space fallback; proxy and CA import; test matrix | M4, M9 |
| R-06 | A container-escape CVE lands and the fix is slow | Medium | High | Whole-image updates; monitoring; a rehearsed fast-release path | M10 |
| R-07 | Scope is too large for the team | High | High | macOS only; strict "must have" list; Kubernetes and assistant deferred; milestones gated by spikes | All |
| R-08 | No suitable CI hardware for VM tests | Medium | High | Fake backend keeps most tests on hosted runners; plan a self-hosted Mac (Q-05) | M0 |
| R-09 | Signing, notarization or entitlements delay the release | Medium | Medium | Do a signed "hello VM" build early (M3-10), not at the end | M3, M10 |
| R-10 | Tool compatibility gaps (Testcontainers, Dev Containers) | Medium | High | Conformance suite with real tools from M4 | M4 |
| R-11 | Agent misuse through the MCP server causes data loss | Low to medium | High | Tiers, approvals, audit; volumes always need approval | M8 |
| R-12 | Name or trademark conflict | Unknown | Medium | Q-03 before any public release | M10 |
| R-13 | Accessibility falls short on GPUI | Medium | Medium | Verify early (V-11); keyboard operation is fully in Marsa's control | M6 |
| R-14 | Disk space is not reclaimed, repeating Docker Desktop's most common complaint | Medium | High | M1-03 proved VZ discard. Verify the product path in M9-03 | M1, M9 |
| R-15 | Numbers quoted from other projects do not hold for Marsa | High | Low | Treat them as targets; publish only Marsa's own measurements | M11 |
| R-16 | A port stops a shared WSL environment or takes over another engine | Medium | High | Verify ownership, target only managed services and run coexistence checks in [14](14-future-platforms.md) | Post-v1 |
| R-17 | A cached list is used as evidence of liveness or as authority to mutate | Medium | High | Retain observation timestamps, invalidate oversized collections and require a fresh identity and workload check | M4 |
| R-18 | Warm scrolling hides expensive inventory rebuilds, retained snapshots or restore stalls | Medium | High | Measure selection, cold draws, wrapped streams and visible callbacks separately. Keep interrupted runs and [soak evidence](spikes/M4-29-apple-silicon.md) | M9, M11 |

## Assumptions

- A small team, mostly AI coding agents directed by the project owner, builds Marsa.
- The owner can provide Apple developer credentials, a signing setup and at least one Apple silicon Mac for testing.
- Upstream Docker static binaries for linux/arm64 and the darwin/arm64 CLI remain available under their current licences.
