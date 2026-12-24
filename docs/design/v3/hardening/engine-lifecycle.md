# Passive desktop launch and managed engine lifetime

The desktop may connect to or launch the per-user daemon. Opening a window,
reconnecting, finishing setup and selecting an environment leave a stopped
guest stopped. The login preference applies to the daemon. There is no
persisted preference to start the guest at desktop launch. The previous
[GUI description](../../../08-gui.md) of an automatic start after setup has
been corrected in line with the requested lifecycle and the daemon's
responsibilities under [D-003 and D-034](../../../15-decisions.md).

## Authority and ownership

```mermaid
flowchart TD
    App["Application session"] --> Notifications["Owner events and notification preferences"]
    Open["Open or reopen workspace"] --> Desktop["Desktop and window services"]
    Desktop --> Store["Owner events, state and inventory"]
    Store --> System["SystemView settings and readiness"]
    System --> Setup["First valid incomplete settings on API 12+ open setup"]
    Store --> Snapshot["Owner snapshot or unavailable"]
    Snapshot --> Running["Cache or already running guest"]
    Desktop --> Visible{"Visible managed Overview with stats and ready or idle guest?"}
    Visible -->|Yes| Watch["One VM capacity stream"]
    Visible -->|No| Cancel["Drop worker and clear sample"]
    Close["Close window"] --> Cancel
    Close --> Release["Release desktop and close window services"]
    Input["Explicit Start or confirmed Restart"] --> RPC["Engine RPC with request ID"]
    Demand["Docker socket demand"] --> Ready["Ensure ready"]
    RPC --> Ready
    Ready --> Guest["Managed guest"]
    Stop["Confirmed Stop or daemon idle policy"] --> Shutdown["Supervisor stops guest"]
    Guest --> Shutdown
```

- [Session](../../../../crates/marsa-gui/src/desktop/session.rs) holds a weak workspace reference. One application subscription survives window close to deliver notifications. One window subscription powers the store. Closing the desktop closes its services. A reconnect invalidates old state and reloads settings for both owners. The selector, inspector, table, cards and each layout share those owners.
- [Layout descriptors](../../../../crates/marsa-gui/src/screens/workspace/layouts.rs) resolve preferences and presentation. Concrete design names belong in registration, style defaults, palette and qualification. The [desktop](../../../../crates/marsa-gui/src/desktop/mod.rs) retains selection, routing, confirmation and child entities. The layout and resource policies make no decisions about engine actions. The [extension procedure](../architecture.md) and fifth fixture remain applicable. The current policy is scoped to one workspace window per application.
- [SystemView](../../../../crates/marsa-gui/src/screens/system/mod.rs) emits setup only on its first valid, incomplete owner settings read on API minor 12 or later. Missing or malformed settings and unavailable daemons cannot authorize a start. Dismissal and completion have no engine side effects. The separate notification preference read is intentional.
- [Inventory](../../../../crates/marsa-gui/src/services.rs) always uses the passive owner API. The [protocol](../../../../crates/marsa-proto/PROTOCOL.md) supports Overview from minor 13, cache preference from 14, larger collections and change events from 15 and activity from 16. Unsupported reads remain unavailable. Older daemons may return partial or unavailable large inventories. The [daemon reader](../../../../crates/marsad/src/typed_api/stats.rs) checks an already running guest even when a stop races a ready event. Notifications, activity, inventory and VM monitoring never need a public managed Docker socket.
- The preview [VM reader](../../../../crates/marsa-gui/src/services/metrics.rs) sends only changed memory and disk values to the two dashboard consumers. Machine keeps its own disk request and has no VM stream consumer. A change of route, observation eligibility, environment or engine readiness drops the observation. Its scoped [runtime task](../../../../crates/marsa-client/src/runtime.rs) aborts on drop. Disconnect clears the last sample. Unsupported RPCs retire until a new observation. Transient failures retry after 5, 10, 20, 40 and then 60 seconds, resetting after a sample.

## Paths that can activate or resume the guest

1. The selected managed engine has explicit Start controls in Overview, Containers, the command palette, environment settings and Machine. Stop and Restart retain confirmation. The [machine command](../../../../crates/marsa-gui/src/screens/system/machine.rs) sends a deduplicated [owner request](../../../../crates/marsad/src/typed_api/engine.rs). CLI and menu bar commands can also request lifecycle actions. Confirmed proxy or network activation can cycle a candidate under a [lifecycle reservation](../../../../crates/marsad/src/typed_api/proxy_activation.rs).
2. Public Docker API connections can activate before any HTTP request. Intentional Docker operations include selected resource details, logs, terminal, pulls and Compose. Third-party Docker clients and authorized daemon agent reads may independently demand a running guest. An external provider's activation policy and any forwarded aliases remain outside the desktop's control.
3. The [supervisor](../../../../crates/marsad/src/supervisor/actor/operations.rs) can retry an activation, resume a guest paused for host sleep, finish a previously interrupted boot or resynchronize the guest clock. An ordinary stopped guest has no pending resume. A live network recovery may also restart subject to daemon policy. No desktop reader should trigger that policy by issuing a Start.

## Findings and regression evidence

Baseline `9ef48bba` and development release builds used the same Mac. The
[fixture](../../../../tests/bench/passive-startup.mjs) runs the normal application
entry point with a fresh temporary home, a fake gRPC owner and a separate
socket counting every Docker connection. The child sandbox restricts outbound
connections to the fixture and denies execution of a sibling daemon. The
review harness is disabled. No real engine or guest participated.

| ID and severity | Reproduce | Cause and fix | Result |
| --- | --- | --- | --- |
| L1 High, startup | `stopped` in either build | A render hook submitted Start once after setup. External review bypassed it. Removed the hook and its latch. | 1 → 0 Start calls. Fixed and verified. |
| L2 High, compatibility | `legacy-stop-race` | API 14 reported ready then stopped during an inventory read. The live fallback below 15 opened the activating socket. Use the passive API throughout and guard unsupported reads. | 1 → 0 Docker connections. API 12 produced no Overview calls. Fixed and verified. |
| L3 High, VM reader | Preview `ready-no-vm-stats` and `stats-recovery` | A completed stream cleared its task and notified the view. Each draw opened another stream. Keep one scoped worker, retire unsupported streams and back off on transient errors. | 181 → 1 requests over 1.5 s after settings. One transient error retried once after 5.016 s. Fixed and verified. |
| L4 Low, preferences | `stopped` | Onboarding probed settings independently. Reuse the first valid window settings load. | 3 → 2 settings reads. Fixed and verified. |
| L5 Medium, connection retry | End both owner streams and keep returning gRPC unavailable from `Meta.Version` | Both subscribers retried every 100 ms throughout the 30 s connection window. [Client](../../../../crates/marsa-client/src/client.rs) now waits 100, 200, 400, 800 ms and then at most 1 s between attempts. | 296 → 30 version requests in approximately 15 s. Fixed and verified. |

All 17 default and 18 preview process cases passed. There were zero Start
or Restart requests and zero demand connections. The matrix exercised
empty, existing, corrupt and legacy settings, stopped, failed, ready, idle,
paused and disconnected states, a persisted remote, an unavailable local
endpoint, a corrupt selection, synthetic host events, reconnect and legacy
capabilities. The first reconnect assertion expected two settings reads in
total. It was corrected to require two on each connection and two surviving
event streams. The initial preview run also revealed an unsupported activity
read on API 12, now guarded at minor 16.

### Additional lifecycle checks

A temporary development build drove real GPUI handlers against the same
socket fixture. Finishing setup issued one context request and one settings
update. Dismissing setup issued neither. A separate run visited Settings,
Overview and Containers, switched to an unavailable remote and back, applied
Lagoon, Studio, Tide and Harbor, and toggled monitoring. Four window reopens
in one process released each previous desktop before replacement. The final
two subscriptions remained live out of six opened across five windows.
All passive cases produced zero starts and zero demand connections. Explicit
Start issued exactly one RPC, confirming the counter. The fixture declined
the request. These supplemental checks used a temporary copy of the entry
point with direct scripted input. The scripts and assertions are local
artifacts. They do not qualify keyboard interaction or durable persistence.

Four targeted GUI tests passed for VM sample projection and layout policy.
Nine daemon tests passed for passive reads, bounded refresh, shared
activation, idle transitions and interrupted sleep handling with test doubles.

### Stopped engine cost

On an Apple M3 Max with 36 GiB and macOS 27.3.1 (26C91), the default release
desktop opened Overview. The fixture rejected baseline Start requests to
hold the same stopped state. Each run waited five seconds after a settings
request, then read 41 [PID samples](../../../../tests/bench/platform/process.c)
over 20.2–20.9 seconds. CPU divides user plus system time by elapsed time on
one logical core. Footprint and RSS below are final process samples. Peak
is lifetime physical footprint. Values exclude the fixture, daemon and VM.
The three runs on each build used fresh homes and OS-warm launches.

| Build | CPU per run | Footprint per run in MiB | Median RSS in MiB | Median peak in MiB | Median interrupt wakeups/s |
| --- | --- | --- | ---: | ---: | ---: |
| Baseline | 0.0057%, 0.0058%, 0.0092% | 120.5, 121.6, 120.5 | 154.8 | 328.2 | 0.64 |
| Revised | 0.0061%, 0.0069%, 0.0053% | 118.4, 120.1, 120.7 | 153.9 | 327.4 | 0.64 |

**The default desktop exceeds the 100 MiB light workload target.** A separate
intermediate `vmmap -summary` snapshot reported 121.5M physical footprint,
31.8M dirty IOSurface, 24.1M dirty graphics and 27.2M allocated in malloc
zones across native and Rust code. These categories do not sum to a unique
allocation attribution. This is a diagnostic sample on a shared workstation.
Other builds ran on the host and foreground visibility was uncontrolled.
An earlier run overlapping other window launches measured 0.847% CPU and
312.3 MiB median footprint, falling to 121.7 MiB at the end. Keep this
outlier separate from the three repeated trials. No CPU improvement or
formal visible-idle qualification is claimed.

### Stable capacity stress

In preview, `stats-steady` sends 60 samples at 50 ms intervals after a
five-second settle. CPU counters and timestamps change while memory and disk
remain fixed. This accelerated three-second diagnostic uses one subscription.
Baseline child CPU times were 156.5, 106.9 and 10.5 ms with 741, 726 and
24 interrupt wakeups. Revised times were 7.7, 8.5 and 22.7 ms with 20, 35
and 64 wakeups. The baseline fails the two-read startup assertion. The
revised projection can publish the first sample only. Window visibility and
other activity varied significantly, so these values cannot establish a
general speedup or GPU savings.

### Idle diagnostics with a simulated owner

A temporary optimized build of the Harbor preview drove individual routes
using GPUI handlers. For a ready engine the fixture served empty images,
networks and volumes and either zero or two idle running containers. It
supplied steady memory and disk readings once a second with changing CPU
counters. Each launch waited about 1.8 s before checking the selected route
and loaded row count, settled another 3.5 s, then took 16 PID readings at
one-second intervals. Each pair shows the two separate processes in order.
CPU and wakeups use the same counters as the stopped probe. Power divides
the process energy delta by elapsed time. Footprint is the per-run median.

| Harbor case before L5 | CPU % | Interrupt wakeups/s | Process mW | Footprint MiB |
| --- | ---: | ---: | ---: | ---: |
| Overview, empty | 0.128 / 4.465 | 3.7 / 65.5 | 2.85 / 69.35 | 75.8 / 303.7 |
| Overview, two idle, monitoring on | 0.334 / 1.214 | 12.4 / 31.1 | 8.88 / 28.13 | 270.9 / 284.1 |
| Overview, monitoring off | 0.358 / 0.175 | 13.3 / 4.7 | 9.09 / 2.64 | 96.0 / 78.8 |
| Containers | 0.241 / 0.094 | 5.8 / 2.5 | 5.91 / 2.42 | 79.4 / 77.5 |
| Settings | 0.222 / 0.008 | 6.3 / 0.9 | 5.72 / 0.10 | 78.3 / 80.1 |
| Command palette over Overview | 0.635 / 0.980 | 19.3 / 27.1 | 16.34 / 24.00 | 287.3 / 287.9 |
| Absent owner socket | 0.102 / 1.240 | 6.4 / 29.0 | 2.26 / 30.84 | 91.7 / 282.3 |
| Owner disconnect and retry | 0.589 / 1.502 | 46.0 / 62.1 | 10.14 / 33.72 | 79.5 / 300.7 |

No sampled interval repeated a settings read, full enumeration or disk
request. Active Overview sampled two containers seven times per stable
interval. With monitoring disabled there were zero owner calls and zero VM
updates during sampling. Settings and Containers received no VM updates.
Overlapping foreground launches disrupted the first Settings and Containers
runs and both command palette runs. On the quieter second Settings and
Containers runs there were zero owner requests. Both palette runs reopened
the observation six times. A separate visibility trace confirmed that short
occlusions retire the worker and that visibility restoration opens a new
observation. Two trace runs saw visibility return after 38 ms and 8 ms.
A concurrent release matrix failed the single-observation assertion on
API 12. That case passed on its own. Keep the test window unobscured.

The empty case reached 4.465% CPU in its second run despite seven version
handshakes and no container stats requests. Other launches and profiling
were active on this workstation. These diagnostic values include foreground
changes, cannot isolate their exact contribution and do not qualify
visible idle CPU, GPU power, a native menu or a real engine.

The disconnect test closed both event feeds with gRPC internal errors,
then accepted connections and returned unavailable from version negotiation.
Only version calls continued. With the revised release entry point the
15.33 s interval saw 30 calls, 0.182% CPU, 6.52 interrupt wakeups/s and
3.81 mW. The call counts are the reliable comparison. The revised probe
used direct startup and one run. The [regression](../../../../crates/marsa-client/src/tests.rs)
injects four refused opens then a permission error. It failed at 0.41 s
before the change and passed at 1.51 s afterwards. Peer checks, one daemon
launch attempt, a 5 s RPC timeout and a 30 s overall connection deadline
are unchanged. A daemon coming back during a prolonged outage can now take
up to a second to be retried within that connection attempt.

Local evidence includes `idle.rs`, `idle.mjs`, `idle-extended.jsonl`,
`lost-production.mjs`, `retry-lost-1.jsonl`, `trace-out.log`,
`retry-normal.jsonl`, `retry-preview-isolated.jsonl`, and the post-change binaries `retry-normal` and `retry-preview` under the lifecycle
output directory.

### Event parser replay

After the event parser change at `a09589b7`, the default release passed
17/17 cases. Two preview matrices and a focused run missed the second
statistics request within 6.5 seconds. In a separate instrumented run a
visibility transition retired the reader and started a new observation
2.61 seconds after the first. This is evidence of timing sensitivity.
There is no visibility trace for each failed trial. The unmodified test
passed in isolation (5.003 seconds) and the complete isolated preview
rerun passed 18/18 (5.002 seconds). The assertions were unchanged.
No attempt made a guest activation request or connected to the demand socket.
See `verified-default.jsonl`, `verified-preview.jsonl`, `verified-isolated.jsonl`,
`stats-traced.log`, `stats-alone.jsonl` and `verified-stable.jsonl` in the
hardening output. Recovery timing under arbitrary occlusion remains open.

### Reproduction

Run on a graphical macOS host with the pinned toolchain, Node, `protoc`
and `sandbox-exec`. Set `PROTOC` if the compiler is outside `PATH`.

```sh
export MACOSX_DEPLOYMENT_TARGET=27.0
cargo build --locked --release -p marsa-gui --bin marsa-gui
node tests/bench/passive-startup.mjs target/release/marsa-gui default
mkdir -p target/qualification
xcrun clang -Wall -Werror tests/bench/platform/process.c -o target/qualification/process
MARSA_SAMPLE_PID="$PWD/target/qualification/process" node tests/bench/passive-startup.mjs target/release/marsa-gui default stopped
cargo build --locked --release -p marsa-gui --bin marsa-gui --features qualification,design-preview
node tests/bench/passive-startup.mjs target/release/marsa-gui preview
MARSA_SAMPLE_PID="$PWD/target/qualification/process" node tests/bench/passive-startup.mjs target/release/marsa-gui preview stats-steady
cargo test --locked --release -p marsa-gui --lib --features qualification,design-preview -- services::metrics screens::workspace::layouts
cargo test --locked -p marsa-client --lib persistent_socket_failures_back_off_without_relaunching
cargo test --locked -p marsad --lib -- supervisor::tests::host_sleep_ supervisor::tests::idle_request_and_pause supervisor::tests::ten_docker_connections typed_api::stats::tests
```

These are process-level integration checks with simulated responses.
Termination by the test driver does not qualify graceful shutdown.
No real power transition, login agent change, cold boot, VM boot or workload
mutation was attempted. Local traces and early failures remain under
`target/qualification/hardening/lifecycle`.

### Additional external preview check

A temporary Unix HTTP fixture exercised the external preview on `a09589b7`. It ran inside an isolated temporary home with outbound access limited to that directory. The unmodified preview displayed one of two successful stats reads, then an unavailable state after two failures, then 80% CPU and 512 MiB from both synthetic rows. When both exited, old utilization disappeared. A separate diagnostic build scripted pointer and Escape input on the Arabic dark Harbor shell. The bell displayed five injected events and two warnings. Another run showed a failed operation and three restarts in Attention before opening the bell, with Recent activity hidden. The earlier server backlog and window visibility affected which requests reached the handler. Local inputs, logs and window-only screenshots are indexed in `target/qualification/hardening/supplement.md`. This evidence cannot qualify continuous event delivery, operating system alerts or a real engine.

### Release entry points after the resource updates

On the `6ddabcfb` sources both full matrices passed again, 17 default and 18 preview. All 35 cases recorded zero unexpected engine activations and zero demand connections. Preview recovery calls were 5.001 seconds apart. Local traces are `passive-row-default.jsonl` and `passive-row-preview.jsonl`. These release entry points used the same simulated service and sandbox restrictions.
