# 14 Future platforms: Windows and Linux

**Decided** in [D-006, D-009, D-018 and D-019](15-decisions.md). V1 targets Apple silicon. The machine is the local Linux container environment. General VM hosting, arbitrary ISO installation and Windows containers are outside this contract. Windows and Linux rows below describe future ports. Connecting to an external context from a Mac does not qualify either port.

## One daemon, three backends

| Host | Local runtime | Ownership and resource boundary | Evidence |
|---|---|---|---|
| macOS 27+ Apple silicon | One VZ VM, rootful guest Docker | Per-user daemon, signed guest artifacts, sparse data disk, approved virtiofs shares | [Packaged runtime](../crates/marsad/src/platform/runtime.rs), [memory measurements](spikes/M9-04-memory.md) and [M3 Max qualification limits](spikes/M4-29-apple-silicon.md) |
| Windows | Dedicated Marsa WSL2 distribution, Linux containers | Own the distribution and workload state. WSL VM resources can be shared with unrelated distributions | Design only. No shipping Win32 daemon transport |
| Linux | Native rootless Docker by default | Own an isolated user service and its data. No guest kernel, VM disk or balloon | Design only. Optional KVM isolation needs separate qualification |

**Proposed implementation.** Share lifecycle coordination above the platform boundary. The [current Hypervisor and Vm traits](../crates/marsa-vm/src/lib.rs) require VM creation, vsock and memory control. They fit VZ. A native process has no virtual disk, guest clock or vsock. Keep these methods on VM implementations. Introduce an engine interface when porting, with a capability query, status, explicit or demand start, passive and activating connections, change notifications, stop and recovery. Bind each operation to a stable runtime identity and generation. Reject stale handles after restart.

```mermaid
flowchart TD
    clients["Owner clients"] --> control["Daemon lifecycle and policy"]
    control --> owned["Managed engine"]
    owned --> vz["Apple VZ guest"]
    owned -.-> wsl["Windows WSL2 distro"]
    owned -.-> native["Linux user service"]
    clients --> external["External context via client"]
```

Solid edges describe the current ownership split. Dotted edges are port designs. The Windows and Linux desktop also need platform GPUI backends, signing or packaging, key storage, per-user IPC and startup integration. The [Unix daemon entry point](../crates/marsad/src/main.rs) and [Apple-only composition](../crates/marsad/src/platform.rs) are concrete porting boundaries. A successful Linux unit build proves neither a local engine nor a GUI port.

### Shared behavior to qualify

| Operation | Required result |
|---|---|
| Owner status, cached list, background observer | No implicit start. Show last observation with its age. After disconnect refresh from an authoritative list before applying further deltas |
| First authenticated Docker client | One activation for concurrent callers. Bound queues and wait time. Require a working engine ping via the selected route |
| Start, restart, stop or delete a container | Resolve the selected engine and immutable container ID. Recheck identity before a confirmed mutation. After an ambiguous disconnect inspect actual state before any retry |
| Close GUI, lock screen, reconnect | Drop view subscriptions. Preserve builds, streams and workloads. Reopen from the daemon snapshot and resubscribe |
| Idle deadline | Only stop an owned runtime after fresh successful workload and activity checks. Unknown state, active builds, clients, paused or restarting containers veto reclamation |
| External engine | Scope IDs and caches to the source. Require explicit user actions on that context. Never change its service, disk, default context or network during local reset, idle stop or uninstall |

## Windows

**Decided:** WSL2 first. Direct HCS requires evidence that WSL misses the targets and a separate support review. No dependency on Docker Desktop distributions, sockets, helpers or VPN services.

**Proposed sequence**

1. Check Windows architecture, WSL version, virtualization availability and distribution names. If unavailable, show setup requirements without silently enabling features. Refuse to claim an existing distribution by name alone.
2. Import a verified, architecture-matched Marsa userland into a dedicated distribution. Reuse the Alpine recipe, not the VZ kernel, EROFS block layout or device assumptions. WSL supplies the kernel. Keep Docker data in the Linux filesystem backed by managed storage. A Windows-hosted VHDX still consumes host disk space.
3. Start the guest service, authenticate the private bridge and check Docker readiness. Use separate, owner-restricted Windows named pipes for management, delegated operations and Docker compatibility. Keep Docker upgrades and half-close behavior intact. Prove identity binding across the WSL boundary before choosing Hyper-V sockets or another bridge. Do not expose unauthenticated TCP.
4. Prefer Linux-side source trees for Linux-heavy builds. Require explicit distribution integration. Resolve Windows paths and links before a grant, test case differences, file notifications and changes to mounted roots. Check automount and interop so guest root cannot silently exceed the approved host access.
5. Verify loopback, conflict reporting, VPN DNS, sleep and WSL restarts in NAT and mirrored modes. Detect lost streams, discard stale forwards and reconnect once per generation. Never silently replay a build or create request.
6. Shut down the owned engine cleanly. If escalation is necessary, target only the verified Marsa distribution. Never issue global `wsl --shutdown`, unregister a distro for normal stop or edit global `.wslconfig`. Do not claim the whole WSL VM was reclaimed while another distribution is active.

**Verify on Windows:** record `wsl --version` and `wsl --list --verbose`. Keep a second test distribution running through stop, recovery and uninstall. Check its process and files survive, and verify the Marsa volume survives a normal restart. Separate total WSL memory from the incremental cost of Marsa.

[Microsoft commands](https://learn.microsoft.com/en-us/windows/wsl/basic-commands) · [Global versus per-distro settings](https://learn.microsoft.com/en-us/windows/wsl/wsl-config) · [Filesystem placement](https://learn.microsoft.com/en-us/windows/wsl/filesystems)

## Linux

**Decided:** native rootless Docker. KVM is opt-in. A native rootless engine has the user's file access. A folder picker alone cannot provide VM isolation.

**Proposed sequence**

1. Check user namespaces, `newuidmap`, `newgidmap`, at least 65,536 subordinate UIDs and GIDs, a private runtime directory, supported storage and rootless networking. Check cgroup v2 delegation before claiming CPU or memory enforcement. Report missing prerequisites without falling back to root or changing system policy.
2. Distinguish discovering the existing rootless socket (normally `$XDG_RUNTIME_DIR/docker.sock`) from provisioning a managed engine. Allocate distinct socket, data root, execution state, service and context. Refuse ownership collisions. No automatic membership in the privileged Docker group.
3. Use a user service and Unix peer checks. Keep owner and delegated APIs distinct from Docker access. Route through one rootless publishing path, verify low-port limitations and preserve loopback defaults. Avoid duplicate VM forwarding and virtiofs. Native bind mounts still require permission and symlink checks.
4. Observe service exit, reconcile workloads and retain named volumes over restart. Expose unsupported VM-only controls as unavailable. A request for KVM isolation must fail explicitly when unsupported. Do not silently move data between native and isolated stores.

**Verify on Linux:** compare `docker --context marsa info` security options, storage driver and cgroup support with the selected configuration. Test a separate existing engine concurrently. Prove native mode starts no VMM, rootless resource limits work where advertised and uninstall leaves the unrelated engine untouched.

[Docker rootless requirements](https://docs.docker.com/engine/security/rootless/) · [Service, socket and limits](https://docs.docker.com/engine/security/rootless/tips/)

## Order after version 1

**Proposed:** qualify Windows first, then native Linux. Revisit using measured demand. Run the [same workload matrix](reference/runtime-qualification.md) for each port. Keep host-specific failures visible and publish no cross-platform performance ranking from a single machine.
