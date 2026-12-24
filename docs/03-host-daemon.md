# 03 Host daemon (`marsad`)

`marsad` is the centre of Marsa. It is a headless Rust process that runs in the user's session, without root, and owns everything on the host: the VM, the Docker socket, networking, shared folders, settings and updates.

## Responsibilities

| Area | What `marsad` does |
|---|---|
| VM lifecycle | Creates, starts, pauses, stops and monitors the Linux VM through a backend |
| Docker socket | Serves the Docker Engine API on a host Unix socket and proxies it to dockerd in the guest |
| Typed API | Serves the Marsa API to the GUI, CLI and MCP server |
| Networking | Forwards published ports, provides DNS names, switches network mode |
| File sharing | Enforces the shared-folder allowlist and attaches folders to the VM |
| Guest control | Talks to `marsa-agent` over vsock: time, ports, certificates, stats, shutdown |
| Settings | Persists configuration and applies it |
| Docker inventory cache | Keeps last-known overview sections on disk and refreshes them while the engine is ready ([D-034](15-decisions.md#d-034-cache-docker-inventory-in-the-daemon)) |
| Events | Publishes a single event stream that every client subscribes to |
| Updates | Planned signed update flow, see [12](12-build-release-update.md#auto-update) |
| Diagnostics | Collects logs and state into a support bundle |

## Internal structure

```mermaid
flowchart TB
    subgraph api["API surface"]
        grpc["Typed API server<br/>gRPC on marsad.sock"]
        dsock["Docker socket proxy<br/>docker.sock"]
    end

    subgraph coreSvc["Core services"]
        sup["VM supervisor<br/>state machine"]
        cfg["Settings store"]
        bus["Event bus"]
        pol["Policy engine<br/>sharing, agent permissions"]
    end

    subgraph subsys["Subsystems"]
        net["Network manager<br/>port forwarder, DNS"]
        share["Share manager<br/>allowlist, virtiofs tags"]
        gctl["Guest control client<br/>vsock"]
        upd["Updater"]
        diag["Diagnostics"]
        pwr["Power and network watcher<br/>sleep, wake, network change"]
    end

    subgraph backends["VM backends"]
        tr["Hypervisor trait"]
        vz["vz backend"]
        kr["krun backend"]
    end

    grpc --> sup
    grpc --> cfg
    grpc --> bus
    grpc --> pol
    dsock --> pol
    dsock --> sup
    dsock --> gctl
    sup --> tr
    tr --> vz
    tr --> kr
    sup --> gctl
    sup --> bus
    net --> gctl
    net --> bus
    share --> tr
    pwr --> sup
    pwr --> gctl
    upd --> sup
    diag --> gctl
```

## The Hypervisor trait

Every VM backend implements the `marsa-vm` contract using platform-neutral types.

```rust
/// A single Linux VM managed by one backend.
#[async_trait]
pub trait Hypervisor: Send + Sync {
    /// Static facts about this backend (name, features it supports).
    fn capabilities(&self) -> Capabilities;

    /// Build a VM from a spec. Does not start it.
    async fn create(&self, spec: VmSpec) -> Result<Box<dyn Vm>, VmError>;
}

#[async_trait]
pub trait Vm: Send + Sync {
    async fn start(&mut self) -> Result<(), VmError>;
    async fn pause(&mut self) -> Result<(), VmError>;
    async fn resume(&mut self) -> Result<(), VmError>;
    /// Ask the guest to shut down, then force after `timeout`.
    async fn stop(&mut self, timeout: Duration) -> Result<(), VmError>;
    fn state(&self) -> VmState;
    /// Stream of state changes, including unexpected exits.
    fn events(&self) -> VmEventStream;
    /// Open a vsock connection to a guest port.
    async fn connect_vsock(&self, port: u32) -> Result<VsockStream, VmError>;
    /// Set the guest's target memory, if the backend supports ballooning.
    async fn set_memory_target(&self, bytes: u64) -> Result<(), VmError>;
    /// Guest network facts (IP, gateway) for the current network mode.
    fn network_info(&self) -> Option<NetworkInfo>;
}

pub struct VmSpec {
    pub cpus: u32,
    pub memory_bytes: u64,
    pub kernel: PathBuf,
    pub initramfs: Option<PathBuf>,
    pub cmdline: String,
    pub root_disk: DiskSpec,      // read-only
    pub data_disk: DiskSpec,      // read-write
    pub shares: Vec<ShareSpec>,   // virtiofs tags and host paths
    pub network: NetworkSpec,     // Nat or UserSpace
    pub console_log: PathBuf,
}

pub struct Capabilities {
    pub name: &'static str,
    pub memory_balloon: bool,
    pub pause_resume: bool,
    pub dynamic_shares: bool,     // add a share without restarting
    pub userspace_network: bool,
}
```

The backend reports its features through `Capabilities`. The daemon can restart the VM to add a share when `dynamic_shares` is false. Backend `Running` reports guest execution. The supervisor promotes the engine to `Ready` after the agent handshake and Docker health check. Tests can enable the `fake` feature to replay guest protocol bytes over an in-memory vsock stream and inject lifecycle failures.

## VM lifecycle

When launched from `Marsa.app/Contents/MacOS`, the daemon resolves the guest
and the signed network helper from that bundle. A cold activation checks the
bundle and the guest manifest on a blocking worker before it opens private VM
storage. It snapshots the current settings for the whole activation, including
both attempts when automatic network selection tries the user-space helper.

The first valid activation creates the sparse data image in the user's private
VM directory. Stop and restart reuse that image. A successful restart records
which settings took effect and clears the restart flag only for that
configuration. Guest health and statistics flow through the local daemon API.
The runtime resolves approved shares at boot. A newly approved root requires a restart before the guest can mount it. [Sharing policy](07-file-sharing-and-storage.md)

```mermaid
stateDiagram-v2
    [*] --> Stopped
    Stopped --> Starting: start requested or first Docker call
    Starting --> Booting: VM created and started
    Booting --> Ready: agent handshake ok and dockerd healthy
    Booting --> Failed: timeout or early exit
    Ready --> Idle: no containers for idle_timeout
    Idle --> Ready: Docker call arrives
    Idle --> Stopping: idle stop enabled
    Ready --> Paused: host sleep
    Paused --> Ready: host wake, time resynced
    Ready --> Stopping: stop requested or update
    Stopping --> Stopped: guest shut down cleanly
    Stopping --> Stopped: forced after timeout
    Ready --> Failed: VM exited unexpectedly
    Failed --> Starting: automatic retry with backoff
    Failed --> Stopped: retries exhausted
```

Rules:

- **Start on demand.** The VM starts when the user asks or when a Docker client authenticates on the local socket. Concurrent connections share the same activation and wait for readiness before sending anything to the guest. A connection can wait up to 180 seconds, including a bounded retry.
- **Ready means usable.** `Ready` requires protocol negotiation, a successful guest clock update, an agent health report of `Ready`, and an independent successful `GET /_ping` over the Docker API vsock port.
- **Idle behaviour is a setting.** An active or waiting Docker connection keeps the engine available. Once the last connection closes, the supervisor checks the guest for running, paused, and restarting containers. The idle countdown starts after a successful empty snapshot, with a fresh successful check required at expiry. A failed or oversized snapshot keeps the VM running.
- **Failures are visible.** Every transition is published, and `Failed` carries the failed stage and a bounded console tail. Retries use a bounded backoff and share a budget across one explicit activation. If VM cleanup fails, the supervisor retains it for another stop attempt before starting a replacement.

### Exclusive maintenance

The supervisor actor can reserve the lifecycle for a single daemon worker. The worker may supply the lifecycle revision from a preview. The actor checks the revision before granting the permit and changes it on grants, releases, and lifecycle transitions. Ordinary start, stop, restart, pause, resume, and new Docker connections report busy while the permit is held. Existing streams stay attached to their original VM until the worker stops it.

The worker must wait for its permit's stop to complete before editing offline VM storage. The permit can also start a candidate from the stopped state without an automatic supervisor retry. Keep the permit through the entire maintenance operation. If the worker drops it before candidate readiness, the actor cancels and cleans up that start before reopening admission. Idle checks resume after release.

### Guest control

`marsad::guest_control::GuestControl` implements the supervisor's guest probe. It applies the [shared protocol limits](../crates/marsa-proto/PROTOCOL.md#guest-message-limits) before allocating for a frame and before accepting a decoded message. One command is in flight at a time. Up to eight commands can wait, and the request deadline includes that queue time. A stalled or out-of-sequence reply closes the session to prevent late replies from matching future requests.

Port, health and stats messages are published to bounded subscribers. If a subscriber falls behind, it must refresh its view. The supervisor drops the control session after a successful pause. Resume negotiates a fresh session, sets the current clock, and rechecks Docker before reporting readiness.

## Typed API

The owner API runs gRPC over `~/.marsa/run/marsad.sock`, defined in `marsa-proto`. The [host protocol contract](../crates/marsa-proto/PROTOCOL.md#host-api) defines versioning and subscription semantics. Use the owner API for cached inventory and management. The private Docker socket carries Docker protocol traffic.

| Service | Methods (summary) |
|---|---|
| `Engine` | `Status`, `Start`, `Stop`, `Restart`, `Reset` (settings and factory modes with distinct confirmation types) |
| `Settings` | `Get`, `Update`, `Watch` |
| `Shares` | `List`, `Add`, `Remove`, `ResolveBind` |
| `DockerDiscovery` | `GetEndpoint`, `EnsureContext`, `EnableRegistryKeychain` |
| `Network` | `Status`, `SetMode`, `ListForwardedPorts`, `PrepareProxyActivation`, `PrepareNetworkActivation`, `ActivateProxy` |
| `Events` | `Subscribe` (server stream of all daemon events) |
| `Stats` | `VmStats` (stream), `DockerOverview`, `DockerRegistryDigest` |
| `Disk` | `Usage`, `Reclaim`, `PrunePreview` |
| `VolumeFiles` | `Read` |
| `Updates` | Defined in protobuf, absent from the [registered services](../crates/marsad/src/typed_api/mod.rs) |
| `Diagnostics` | `Collect` (returns a bundle path), `Logs` (stream) |
| `Agents` | `OpenSession`, `ListClients`, `ListPendingApprovals`, `Approve`, `Deny`, `ListGrants`, `RevokeGrant`, `ListAudit` (see [10 MCP](10-mcp-server.md)) |
| `AgentOps` | Engine operations performed on behalf of MCP clients. Every call names the client, passes through the policy engine and is written to the audit log. `marsad` executes the operation against dockerd itself; the MCP server never touches the Docker socket |
| `Meta` | `Version`, `Capabilities` |

`Network.Status` returns the current configured mode and, for an active guest, the actual attachment and the latest connectivity reason observed at boot or during a live check. Guest and gateway addresses come from the backend's latest observation. Callers can use `MarsaClient::network()` to query this status. The status call does not start the engine.

`Network.SetMode` saves only the configured mode in the same transaction as
other settings edits. It requires the socket owner and a request UUID. Its
response pairs the saved mode with any independently observed attachment,
addresses and boot reason. A stopped or unobservable guest has no active
details. Replaying a request UUID returns the original response, while
`Network.Status` reads the current observation. The change takes effect on
the next cold activation.

API rules:

- Versioned package (`marsa.v1`). Additive changes only within a major version.
- Every mutating call is idempotent or carries a request ID.
- `Events.Subscribe` takes a snapshot and its cursor together, then sends subsequent events in sequence order. A slow client whose buffer has filled reconnects for a new snapshot.
- Engine lifecycle and settings update RPCs deduplicate retries by UUID for a bounded period within the daemon process. Stop can cancel a pending start. A restart with the same UUID joins or replays its earlier result.
- The daemon accepts engine lifecycle commands when a VM runtime is attached. Stats and guest health reflect observations from the current guest session.

For a settings reset, send `PrepareSettingsReset` with a fresh request UUID.
After the user confirms, send `ResetSettings` with the returned token and a
separate request UUID. The owner-only API allows one outstanding settings
challenge, which expires after 60 seconds and is invalidated by a settings
revision or configuration member change. Retrying the original confirmation
UUID and payload replays its result without applying the reset again. The
daemon persists the defaults atomically, then publishes the new settings
revision. Settings reset leaves the VM disk and grants intact.

Factory reset has separate preparation and confirmation messages. On
confirmation the daemon reserves the supervisor, stops any guest and blocks
new storage mutations and reads during replacement. It records the prior
settings, raw disk and grants in a private journal before installing defaults.
If interrupted before commit, it restores the original generation before
serving either socket. After commit it completes backup cleanup. The next
guest boot formats the fresh sparse disk.

Clients use `marsa_client::DaemonEndpoint::discover()` to locate the current
user's socket. The client checks the private socket and its kernel-reported
peer UID, then calls `Meta.Version` before exposing the typed service
clients. The connection reports the API minor revision supported by both
sides. To retry another RPC after a disconnect, open a fresh connection and
keep the original request ID and payload for interrupted mutations.

The private `agent.sock` serves only `AgentOps`. Its clients authenticate
with a short-lived capability from `Agents.OpenSession` on `marsad.sock`.
The daemon selects the principal and project from that session. Delegated
execution initially exposes engine status. The owner approval queue retains
immutable request details for providers that support an identity-bound mutation. The owner socket
authenticates the trusted local account through Unix peer credentials.
Agent tokens do not authorize owner approval RPCs. The [approval design](10-mcp-server.md#approval-flow)
describes the trust boundary and available operations.

The event subscription reconnects and checks the API version again. It
delivers a replacement snapshot when the stream identity changes or a
newer snapshot covers a gap. It suppresses a snapshot at an already
delivered cursor and checks that live updates follow the cursor in order.

## Docker socket proxy

`marsad` listens on `~/.marsa/run/docker.sock` (mode 0600, owner only) and forwards each connection to dockerd in the guest over vsock. The [request sequence in section 4](02-architecture-overview.md) separates transport from guest authorization.

The proxy opens a separate stream
on guest vsock port 5001 for each authenticated client. The daemon holds
the listener under its instance lock, checks the Unix peer UID and limits
the proxy to 128 live connections. Each relay uses an 8 KiB buffer in each
direction and streams bytes as backpressure permits. A write half-close
still lets an attached client receive output. A full client disconnect
drops the upstream stream, including when opening it is still in progress. If engine activation fails,
the proxy returns a Docker JSON error with HTTP 503, or HTTP 504 if the
startup deadline expires.

The [guest manifest](../guest/versions.toml) currently selects Docker 29.10.2. The following API and workload-state references describe the 29.10.0 baseline. Repeat the [runtime checks](reference/runtime-qualification.md) for each packaged release.

Docker Engine 29.10.0 exposes API v1.57. The upstream contract specifies
HTTP connection upgrades for attach and exec, along with raw or multiplexed
output. BuildKit also uses an upgraded session alongside the build request.
The proxy leaves these streams and HTTP message framing intact.
[Docker API v1.57](https://raw.githubusercontent.com/moby/moby/docker-v29.10.0/api/docs/v1.57-swagger.yaml)
· [BuildKit session handler](https://github.com/moby/moby/blob/docker-v29.10.0/vendor/github.com/moby/buildkit/session/manager.go#L42-L86).

Proxy rules:

- **Transparent by default.** Requests and responses are forwarded unchanged, including connection upgrades used by `attach`, `exec` and BuildKit.
- **Bind policy.** The host proxy does not parse create bodies. Docker calls the [guest authorization plugin](../crates/marsa-agent/src/authorization/mod.rs), which consults the daemon for explicit bind sources. Agent traffic does not use this socket at all; it goes through the `AgentOps` service of the typed API, where the permission policy applies.
- **Compatibility boundary.** The proxy relays engine responses. Host networking, mounted paths, authorization and platform support still constrain workloads.

Run the Docker proxy system test on Apple silicon from the workspace root.
Set `MARSA_VZ_GUEST_DIR` to the output of `cargo xtask guest all` and
`MARSA_VZ_NETWORK_HELPER` to the built userspace network helper. Put the
Docker CLI and `docker-buildx` on PATH.

```sh
MACOSX_DEPLOYMENT_TARGET=27.0 cargo test --locked -p marsad \
  --test packaged_runtime packaged_docker_socket -- --ignored --nocapture
```

The test uses a temporary home, a signed test bundle, and an isolated Docker
configuration. It builds a fixture using binaries from the guest image,
runs interactive CLI tests with a PTY, and samples daemon RSS while reading
a Docker save archive larger than 2 GiB. It also cancels 140 log-follow
requests to verify that the guest bridge continues accepting connections.

The idle check queries the pinned API's filtered container list over vsock.
The `/info` running counter cannot stand in for this list because Docker
accounts for restarting containers as stopped in its metrics. The
supervisor limits each observation to 64 KiB and two seconds.
[Pinned container list](https://github.com/moby/moby/blob/docker-v29.10.0/daemon/list.go)
· [Pinned state counters](https://github.com/moby/moby/blob/docker-v29.10.0/daemon/monitor.go#L24-L33).

To verify on-demand startup, use the same signed fixture and run the test
below. Ten concurrent `docker ps` calls share one activation, and running,
paused, and restarting workloads keep the VM available through the idle
timeout. The next call wakes the VM after the workloads stop and the idle
deadline passes.

```sh
MACOSX_DEPLOYMENT_TARGET=27.0 cargo test --locked -p marsad \
  --test packaged_runtime packaged_docker_starts_once_on_demand -- --ignored --nocapture
```

## Inventory persistence

[Stats](../crates/marsad/src/typed_api/stats.rs) waits on lifecycle notifications while stopped. In Ready or Idle it waits five seconds before the first sweep. The [Docker observer](../crates/marsad/src/typed_api/inventory_events.rs) publishes invalidations to clients and signals a single pending refresh. Neither path takes a public Docker activity lease.

| Condition | Daemon action |
|---|---|
| Quiet engine | Reconcile containers, images, networks and volumes 60 seconds after the prior sweep finishes. Fetch version until the first success in a running session |
| Burst of changes | Retain one pending signal. Start no earlier than five seconds after the last sweep completed. An event during a sweep can schedule one more pass |
| Short event stream failures | Reconnect after 1, 2, 4, 8, 16, then 30 seconds. A stream attempt lasting 30 seconds resets the delay. Reconnection invalidates inventory |
| Engine leaves Ready or Idle | Cancel the background sweep and observer, including retry timers. A checkpoint already submitted may finish |
| Disk usage | No periodic daemon scan. A disk cache miss returns a miss immediately. A live request can still scan for up to 40 seconds. The visible Overview can request fresh data |
| Concurrency | At most one live read per cacheable section. Skip a busy background section. Stats and activity share 16 permits. Foreground admission waits up to one second. Cache hits bypass the permits |

The limits apply to owner overview calls. Docker socket clients remain on the separate relay path. The reconciliation period trades some offline snapshot freshness for fewer calls. Clients can request live data without waiting for the periodic pass.

The [cache](../crates/marsad/src/typed_api/inventory_cache.rs) compares bytes per section. Identical data advances observation time in memory. Changed content checkpoints all sections through a serialized blocking worker and private atomic replacement. A failed checkpoint leaves live reads usable and the next observation retries. After restart the timestamp can reflect an earlier successful checkpoint. A successful live collection above the 2 MiB cache limit evicts the previous section. Container stats and activity history stay live. Cache entries are observations, never authority to stop the VM, grant access or mutate a resource.

Restore reads only a regular checkpoint, with a 64 MiB encoded cap. Six compact 2 MiB byte arrays need at most 48 MiB plus metadata. Unknown keys and oversized sections are discarded. An oversized legacy file is a cold cache. Confirmed factory reset excludes overview reads, drains the checkpoint writer and removes the disposable file and memory snapshot before replacing the managed disk. If the later transaction fails, a future live read can rebuild the cache.

## Settings

**Proposed.** Stored as TOML at `~/.marsa/config.toml`. The daemon is the only writer; clients change settings through the API.

The daemon writes `schema_version = 1`. It accepts the unversioned draft format (also identified by version 0), applies defaults for omitted keys, validates the values, and writes the current version when persisting settings. It rejects unsupported versions and unknown keys. The TOML document limit is 256 KiB.

| Group | Keys |
|---|---|
| `vm` | `cpus`, `memory`, `backend` (`vz` or `krun`), `idle_stop`, `idle_timeout` |
| `disk` | `data_size_limit`, `auto_reclaim` |
| `shares` | list of host paths |
| `network` | `mode` (`auto`, `nat`, `userspace`), `proxy` settings, `dns` overrides |
| `ui` | `language` (`system`, `en-US`, `ar`), `theme` (`system`, `light`, `dark`), `logs.buffer` (`compact`, `medium`, `full`), `logs.local_timestamps` |
| `updates` | `channel`, `auto_check`, `auto_install` |
| `agents` | permission defaults for MCP clients |
| `telemetry` | `enabled` (default false) |

- VM defaults are two CPUs, automatic memory sizing at half of host RAM capped at 8 GiB, `vz`, and idle stop after 300 seconds. Explicit memory is in bytes and must be at least 512 MiB. The hypervisor validates resource limits at startup.
- Idle stop releases the VZ worker and network helper when the idle timeout expires. See the [host footprint measurements](spikes/M9-04-memory.md).
- Disk limits are specified in bytes. The default sparse disk limit is 64 GiB, with automatic reclaim enabled where supported. The minimum limit is 1 GiB.
- Shares are empty by default. The settings parser checks absolute UTF-8 path syntax. The daemon checks changes to the share list against the canonical allowlist and protected directories. `Shares.List`, `Shares.Add`, and `Shares.Remove` manage persistent writable grants through the same settings revisions and atomic config file. M4-06 handles attachment and bind-mount prompts.
- Networking defaults to `auto` with host DNS and proxy discovery. Override DNS with IP addresses in `network.dns`. Set `network.proxy.http` or `network.proxy.https` to an HTTP or HTTPS proxy URL. Credentials belong outside this file. Proxy injection into containers (`network.proxy.inject_into_containers`) requires opt-in.
- The UI follows system language and appearance by default. Updates are checked automatically on the stable channel, with automatic installation off.
- Agent operations ask for approval per client and project by default. The `agents.operate_approval` alternatives are `always_ask` and `deny`. `agents.advanced_access` defaults to false. The destroy and host-affecting tiers always require approval.
- Settings replacements use compare-and-swap revisions and an atomic rename of a private file in the config directory. Idle policy changes apply to the supervisor live. Boot-time changes report `restart_required` until the VM runtime is rebuilt with the new settings. VM CPU, memory, disk size, shares, backend and network settings are included in that check.
- Telemetry remains disabled pending [Q-10](16-risks-and-open-questions.md#open-questions-for-the-project-owner).

Saved container configuration sets live under `ui.container_config_sets`. They are
optional in schema version 1 and use the same private settings file and revision
checks as other desktop preferences. Environment and label values are stored in
that file. Use a secret provider for values that need separate protection.

Maintenance review schedules live under the optional `ui.maintenance_reviews`
setting and use the same owner API and private configuration file. The daemon
persists schedules. The open desktop workspace runs reviews and holds their
latest results in memory. A reopened workspace starts a fresh interval
after loading settings. Closed and missed intervals are never replayed.

## Diagnostics archive

The owner-only Unix API creates one private tar archive in `~/.marsa/diagnostics/` when explicitly asked, even with the engine stopped. Review the archive before sharing it. Collection makes no network requests. Replaying a request ID while the daemon retains its result returns the same path.

The archive includes build and protocol versions, selected settings, engine state and history, network modes and boot result, and redacted log summaries. Settings contain resource limits, feature flags, and counts. Docker and containerd inherit the guest console from PID 1. The collector summarizes those engine records from the console tail. It uses approved record types, levels, and boot-stage timings and drops free-form messages and fields, including paths, environment values, and tokens. Missing or inaccessible logs are recorded by status. [Guest init](../crates/marsa-init/src/platform/linux.rs), [process supervisor](../crates/marsa-init/src/platform/linux/supervisor.rs).

## Filesystem layout on the host

Selected paths from [MarsaPaths](../crates/marsa-core/src/paths.rs).

```text
~/.marsa/
├── config.toml
├── run/
│   ├── agent.sock          # delegated agent RPCs
│   ├── marsad.sock          # typed API
│   ├── docker.sock          # Docker Engine API
│   ├── marsad.pid
│   └── marsad.lock
├── vm/
│   ├── data.img             # sparse data disk
│   └── console.log
├── logs/
│   └── marsad.log
├── diagnostics/             # user-requested support archives
├── state/
│   ├── docker-inventory.json # last inventory checkpoint
│   ├── grants.json          # agent permission grants
│   ├── agent-audit.jsonl    # private audit, with rotated segments
│   └── update/
└── bin/                     # optional tool links
```

The read-only guest image (kernel and root filesystem) ships inside the app bundle, not in `~/.marsa`, so it is replaced atomically with each update.

## Process supervision

- From the signed app, `Contents/MacOS/marsad login status`, `enable` and `disable` read or change the start-at-login setting for the current user. Service Management stores the setting. If macOS requests approval, enable Marsa under **System Settings → General → Login Items & Extensions**.
- The bundled per-user LaunchAgent uses `SMAppService.agent(plistName:)` from macOS 13 onward. [Apple documents](https://developer.apple.com/documentation/servicemanagement/smappservice/register%28%29?changes=_4) that an approved LaunchAgent starts when registered and on subsequent logins. Unregistering removes the job and terminates the running agent. The plist uses bundle-relative `BundleProgram` to locate `Contents/MacOS/marsad`.
- The GUI and CLI can start `marsad` through `marsa-client` when the socket is absent or refuses connections. A packaged client verifies the containing app and the sibling daemon signatures before starting the daemon as the current user. The daemon lock resolves simultaneous launches. On-demand starts leave the start-at-login preference alone.
- `marsad` holds an exclusive lock on `marsad.lock` so only one instance runs per user. On SIGINT or SIGTERM it closes Docker connections, drains the local API, removes both sockets and the PID file, and releases the lock. The lock file stays in place for the next launch.
- With start at login enabled, launchd restarts the daemon after a crash or a nonzero exit. The agent stays stopped after a successful exit. On restart the daemon reattaches or cleans up any orphaned VM before accepting requests.

To verify registration, crash recovery and cleanup on a logged-in macOS desktop, build the daemon and run the isolated fixture.

```sh
MACOSX_DEPLOYMENT_TARGET=27.0 cargo build --locked -p marsad
python3 packaging/macos/smoke-login-agent.py target/debug/marsad
```

The fixture uses an ad-hoc signature, a unique label and a temporary home. On macOS 27.2.1 the 27.0-targeted binary registered without an approval prompt, started in the Aqua session, restarted after SIGKILL and disappeared from launchd after explicit disable. Repeat login behavior follows the Apple registration contract.

## Sleep, wake and network changes

| Event | Action |
|---|---|
| Host will sleep | Pause the VM if the backend supports it |
| Host woke | Resume the VM, send the current time to the agent, re-check network mode, refresh port forwards |
| Network changed | Re-evaluate `auto` network mode and refresh DNS. Keep the current approved proxy |

On macOS, the daemon uses [IOKit sleep and wake notifications](https://developer.apple.com/library/archive/qa/qa1340/_index.html) on a private dispatch queue. It allows idle sleep immediately and gives the supervisor up to two seconds to finish a pause before acknowledging system sleep. A wake resumes a guest paused by the watcher. The resume handshake updates the guest clock before declaring the engine ready. If the guest stayed running, the daemon updates the clock on its active control session. A boot interrupted before Docker starts is cleaned up and restarted after wake. Once Docker may be running, the supervisor keeps the same VM and rechecks readiness after wake. Pending startup requests wait through either path.

The daemon uses a [Network framework path monitor](https://developer.apple.com/documentation/network/nw_path_monitor_t?language=_5) for default network path changes. The initial snapshot establishes the baseline. Changes are coalesced and published as transient `HostEvent` messages on the same stream as sleep, wake, and engine state. Later network tasks consume these events for configuration and forwarding refreshes.

### Manual sleep and wake test

On a Mac with Apple silicon, use the packaged guest artefacts and the signed user-space network helper to run the entitled harness.

```sh
MARSA_ENTITLED_DAEMON_POWER=1 \
MARSA_VZ_NETWORK_HELPER=/absolute/path/to/marsa-net-helper \
  bash crates/marsa-vm-vz/tests/run-entitled.sh /absolute/path/to/guest
```

After the test prints `M3-11 ready for manual system sleep`, choose Sleep from the Apple menu. Wake the Mac within two minutes. The test requires the event stream to report host sleep, engine pause, host wake, and engine readiness in that order. It brackets Docker's guest `SystemTime` sample with host timestamps and checks both bounds against the one-second limit. Set `MARSA_POWER_WATCHER_PREFLIGHT=1` to verify guest boot, notification registration, and clock sampling before attempting a sleep cycle. [Pinned Docker clock source](https://github.com/moby/moby/blob/docker-v29.10.0/daemon/info.go#L52)

### Measuring managed lifetime

In the [isolated Mac exercise](spikes/M4-29-apple-silicon.md), ten Docker clients shared a cold activation. Running, paused and restarting containers prevented idle shutdown. The test also checks disappearance of the helper and VZ worker independently of the reported engine state. An empty list or a closed window cannot replace the supervisor's workload and connection checks. Use the [resource accounting protocol](reference/runtime-qualification.md#resource-accounting) when the GUI reconnects.

## Observability

- Structured logs with levels use JSON lines and rotate daily in `~/.marsa/logs/`. The daemon keeps at most seven dated logs. `marsad.log` points to the current log.
- The event bus is the user-visible history: VM transitions, port forwards, share changes, update steps, agent approvals.
- No telemetry leaves the machine unless the user turns it on.
