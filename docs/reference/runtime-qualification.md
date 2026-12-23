# Running Docker without Docker Desktop

Use this guide to distinguish local engine support, client compatibility and resource measurements. [Host matrix](../14-future-platforms.md) · [Supervisor](../03-host-daemon.md) · [Conformance plan](../09-cli-and-docker-compat.md#compatibility-checklist).

## Trace the owner first

| Layer | Source | Check |
|---|---|---|
| Host tools | [CLI and plugin assembly](../09-cli-and-docker-compat.md#bundled-upstream-binaries) | Marsa's Docker wrapper, upstream Docker CLI, Compose and Buildx run on the host. A user PATH entry or an existing external context alone proves nothing about the engine |
| Endpoint | [Daemon startup](../../crates/marsad/src/platform.rs), [paths](../../crates/marsa-core/src/paths.rs) | Owner management, delegated AgentOps and Docker compatibility use three distinct sockets. Keep the optional system link off for qualification |
| Activation | [Supervisor](../../crates/marsad/src/supervisor/mod.rs), [activity lease](../../crates/marsad/src/supervisor/docker.rs) | Concurrent cold clients share a start. A live public Docker stream protects the runtime. A cached list never proves the engine is ready |
| VM | [VZ composition](../../crates/marsad/src/platform/runtime.rs), [guest recipe](../05-guest-image.md) | Verify bundle, manifest, read-only root and private writable data disk. Only the managed VM may be stopped on idle |
| Docker request | [Relay](../../crates/marsa-dockerproxy/src/lib.rs), [guest authorization](../../crates/marsa-agent/src/authorization/mod.rs) | Preserve upgrades and backpressure. The host byte relay is not an HTTP firewall. Guest authorization and mounted roots serve different purposes |
| Host reachability | [Network policy](../06-networking.md), [shares](../07-file-sharing-and-storage.md) | Check host listener and bind behavior independently of Docker create/start results. Loopback is the default. A new share requires a VM restart |
| Snapshot | [Overview](../../crates/marsad/src/typed_api/stats.rs), [cache](../../crates/marsad/src/typed_api/inventory_cache.rs) | Distinguish offline observation, running-only refresh and user-triggered activation. Live counters, permission checks and workload liveness cannot come from the snapshot |

## Packaged Apple silicon smoke check

Use a disposable macOS 27+ account with the packaged app, Docker Desktop absent, no endpoint overrides and no third-party Docker plugins. Open Marsa, register the `marsa` context in Settings and leave the system socket link off. Verify the endpoint **before** sending workload commands. This subshell exits if it points elsewhere. The last step pulls a public image if absent and removes only its own test container. It does not clean images or volumes.

```sh
(
  set -eu
  unset DOCKER_HOST DOCKER_CONTEXT DOCKER_CONFIG DOCKER_TLS_VERIFY DOCKER_CERT_PATH
  docker_cli=/Applications/Marsa.app/Contents/Resources/bin/docker
  endpoint=$("$docker_cli" context inspect marsa --format '{{.Endpoints.docker.Host}}')
  test "$endpoint" = "unix://$HOME/.marsa/run/docker.sock"
  test -S "$HOME/.marsa/run/docker.sock"
  "$docker_cli" --context marsa version
  "$docker_cli" --context marsa info --format '{{.OSType}}/{{.Architecture}}'
  "$docker_cli" --context marsa compose version
  "$docker_cli" --context marsa buildx version
  "$docker_cli" --context marsa run --rm hello-world
)
```

Expect both client and server versions, Linux on the guest architecture, both plugins and a successful container exit. Plugin versions alone do not qualify builds or Compose networking. If the context differs, stop and inspect the selected account and configuration. Never overwrite another context or switch the global default to make the check pass. An explicit Docker request may start the VM. Use owner status for passive observation.

## Regression checks

With the [pinned toolchain and protoc](../../crates/marsa-proto/PROTOCOL.md), run from the repository root on a Unix host that allows private sockets.

```sh
cargo test --locked -p marsad --lib typed_api::
cargo test --locked -p marsad --lib supervisor::
cargo test --locked -p marsad --test typed_api overview::
cargo test --locked -p marsa-dockerproxy --test proxy
```

The forwarding tests use real host sockets. They hold a loopback port open, release it and require the daemon to recover without a new guest event. They also check the bound address and port after each LAN policy change and verify that disabling LAN access closes existing wildcard connections.

The cache fixture submits 60 identical updates after the initial write and requires the same file and bytes, with an advanced live timestamp. It checks migration from the prior byte-array JSON format, concurrent sections, failed checkpoint retry and invalidation when a collection outgrows the cache. These assertions measure file replacement behavior. They do not estimate whole-app CPU or RAM savings.

The paused-clock test models a ready engine for the first 300 seconds with no changes, immediate successful reads and no competing clients. It counts 21 scheduled sections over five passes, including one version request and zero disk scans. The burst test coalesces 1,000 signals. These are scheduler tests. For a host measurement, trace actual guest requests separately with Overview closed and open. Disconnect the event stream, check retry spacing and verify eventual reconciliation. Run factory reset tests only against disposable fixtures.

On a signed Apple silicon runner, follow the [packaged socket instructions](../03-host-daemon.md#docker-socket-proxy) and [memory fixture](../spikes/M9-04-memory.md#reproduce). Confirm the requested test actually ran. A platform-filtered binary reporting zero tests is not evidence. Exercise the following on isolated fixtures before promoting a runtime.

| Scenario | Pass evidence |
|---|---|
| Cold fan-in, stop during boot, failed ping | One managed environment, no premature Ready, bounded error or cancellation, later explicit retry works |
| Container lifecycle | Use a pinned image. Create, start, inspect, attach, exec, pause, resume, restart and remove by ID. Confirm exit status, stream shutdown and absence of stale rows. A duplicate name in another context stays untouched |
| Compose and Buildx | Build locally with and without cache, start two services, check service DNS and a loopback port, recreate a service and verify named volume content. Keep unrelated projects running |
| Mounts and network | Approved source edits propagate. Unapproved bind fails. Test read-only access, port conflict and release, DNS/VPN switch, LAN opt-in and rollback. Compare named volumes with bind mounts for database writes |
| Close and reopen | During an active stream, close GUI, reopen, reconnect and verify identity and cursor recovery. Check file descriptors, subscriptions and buffers return to baseline |
| Idle and recovery | Keep running, paused and restarting containers alive. Require a fresh empty check at timeout. Disconnect the agent during a check and confirm no shutdown. Restart with the same data disk and verify volume content |
| Loss of host service | Exercise sleep/wake and engine or helper exit. Recover only owned resources. Reconcile after event gaps and check no duplicate mutations or orphaned listeners |

## Resource accounting

**Proposed measurement protocol** for [M11-01](../plan/M11-performance.md). Keep host build, backend, image digests, resource caps, project contents and power mode fixed. Separate absent images, stopped VM with image present, warm engine, UI process restart and window restoration. Record first usable interaction, not just first paint. Use at least 30 paired runs per condition, with warm-up separately reported. Save p50, p95, max, errors and sample counts. Run the [72-hour soak](../13-testing-and-benchmarks.md#soak-test) before drawing long-term conclusions.

- Record GUI, daemon, network helper and VMM separately. Track host footprint, CPU time, wakeups, open descriptors, disk bytes written and guest memory pressure. Guest memory is already represented in the VMM. Do not add it a second time.
- Record stopped, ready-empty, active, one minute after workload exit and after idle timeout. The shipping default is 300 seconds. The [M9-04 fixture](../spikes/M9-04-memory.md) used **four** seconds and observed the worker and helper gone by 4,417 ms. Balloon inflation alone did not return equivalent host footprint. Do not extrapolate the fixture timeout to users.
- Compare beginning and end of each workload phase. Capture logs, event counts, pending requests and process identities on growth. Never dump raw Docker payloads or credentials into benchmark artifacts.
- The earlier UI-only Linux software-rendering comparison cannot qualify this workspace's patched GPUI build, Apple virtualization, WSL2 or rootless Docker. Keep targets separate from release results.

### Isolated Apple silicon measurements

The [release fixture](../../tests/bench/README.md) bypasses the user's Docker context completely. Record the daemon-only baseline before the first activating call. Use a fresh bundle, private data disk and explicit private socket. Time Docker version through readiness separately from GUI socket acceptance, first usable input and window restoration. Validate teardown by observing worker exit. Never stop a process identified by a global name search. The [M3 Max results](../spikes/M4-29-apple-silicon.md) leave the 30-pair and 72-hour gates open.
