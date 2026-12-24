# M6-17 · Live Docker qualification and sample coverage

The three configured Unix paths still had no listener. Stopped owner machines stayed stopped. A separate Lima 2.3.1 home contained just the disposable instance `mh170`, backed by Apple virtualization, 3 vCPUs and 3 GiB RAM. Its cached Ubuntu 26.04 arm64 image matched the pinned SHA-256. No host mounts, SSH agent, owner keys or TCP port forwarding. Administrative commands ran only inside this guest.

Two unmodified Docker 29.10.2 daemons from the verified arm64 archive used separate data, execution, PID and socket paths. The host saw private Unix forwards for A and B. A held 64 running containers, B held one. Containers used a locally imported image with pulling and networking disabled. All carried `marsa.test=mh170`. The probes checked inventory, label and name before issuing lifecycle commands. The app used a temporary home and configuration, a pinned external socket and a sandbox denying other outbound connections and sibling daemon launches. No Docker Desktop, host installation or changes to existing contexts, VMs or resources.

## Sampling experiment

The [per-round results](results/docker-cohorts.csv) use real one-shot stats requests to A. Both strategies used the same listing, eight concurrent requests and at most 48 starts per round. Series order was fixed, rotating, rotating, fixed. A round here models one new cohort. The desktop deliberately repeats a cohort between listing refreshes. These times do not predict desktop sweep duration.

| Measure | Fixed first rows | Rotating rows |
|---|---:|---:|
| Four rounds per strategy without a time cutoff, median duration | 12.204 s | 12.181 s |
| Coverage after two unrestricted rounds | 48/64 | 64/64 |
| Median time with the existing deadline, eight rounds per strategy | 8.005 s | 8.005 s |
| Median requests started / usable replies by deadline | 40 / 32 | 40 / 32 |
| Total starts / usable replies over eight rounds | 312 / 248 | 313 / 249 |
| Unique identities after the second bounded round in both repeats | 32/64 | 64/64 |
| Median spread of Docker reading timestamps in one bounded round | 6.075 s | 6.085 s |
| Largest spread | 6.149 s | 6.184 s |
| Median of per-round P95 request durations | 2.037 s | 2.044 s |

The experiment measured engine request load, completion and relative age within a round. Outstanding Python futures could finish during the two-second pause. Late results earned no credit. The engine's CPU and every sample's absolute wall-clock age were not measured. One extra request across eight rounds is within the existing ceiling. The regression fixture reproduced 32 distinct IDs where 64 were expected. The same stable-order test now passes.

## Policy in the preview

[Client selection](../../../../crates/marsa-client/src/docker/overview.rs) counts running rows and wraps once from a per-task offset. The [desktop worker](../../../../crates/marsa-gui/src/desktop/overview.rs) reuses the targets for the existing 15-second inventory interval or until the managed snapshot changes. It advances from the first reading of a new cohort. A fully successful census resets to zero. Otherwise it advances by requests started, backing up one wave of eight on an incomplete response, with a minimum advance of one. The managed task keeps a weak snapshot identity, drops its strong inventory reference before network awaits and checks identity again before publishing. A target change invalidates the task.

No extra poll, lifetime sample cache or cross-cohort ranking. CPU and memory history break independently when contributing IDs change. A failing regression joined two aggregate points with different contributors. The corrected test requires a gap and keeps the new reading. Network deltas require common identities and monotonic counters. Incomplete coverage remains visible.

With stable order and all 48 successful, 49, 1,000 and 50,000 running containers require at least 2, 21 and 1,042 cohorts respectively. Even at one cohort every 15 seconds the last case takes over four hours. Misses, frequent switches, reordering, inventory churn and disabled monitoring can extend the delay indefinitely. This bounds the cost of monitoring. It cannot guarantee current global top consumers.

## Lifecycle and recovery

A Docker CLI control sent pause, resume, three restarts, stop and start only to B's labelled test container. Restarts and stops used a one-second grace interval for this control. A's checked start time and inventory count did not change. Both runs exposed lifecycle events and fresh log lines. The Arabic dark Harbor preview read the B identity, a single real workload, CPU and memory. The GUI observed these control operations.

| Control | Earlier probe | Updated probe |
|---|---:|---:|
| Pause / resume | 50 / 38 ms | 41 / 71 ms |
| Three restarts | 1173 / 1811 / 1110 ms | 1143 / 1146 / 1128 ms |
| Stop / start | 1062 / 246 ms | 1098 / 107 ms |
| Provider outage from second 33 | Still connected at +20 s | Checking by +17 s, unavailable by +37 s |
| Other inventory | 64 running | 64 running |

A full missed inventory now enters the checking state. Previously the interface could report connected until the second missed inventory. Follow-up captures bracket the first transition at +12 to +17 seconds and the second at +32 to +37. After requesting B's restart at second 94, the window showed version, CPU and memory again by second 101. Polling and scheduling limit precision. This capture establishes one recovery sequence. The maximum outage remains unknown. See the local `continuation/real2` and `continuation/real4` images.

In a separate run the open Arabic notification panel changed from pending on tick 7 to successful on tick 8. The screenshot at second 16 showed 12 real events, including B's restart. The panel closed on tick 30. This verifies in-app history. OS notification authorization, actual delivery of an unhealthy alert, managed guest recovery and simultaneous multi-engine writes remain outside this result. See `continuation/bell`.

## Client regression

A separate probe linked to the real release client checked B's label, full ID, exact socket and name before mutation. It used a private configuration, the discovered external endpoint and its management client. Trying the local managed-owner connection first correctly refused this external socket. No identity or permission check changed.

With Docker's own grace interval, the client on `77e488a6` acknowledged pause in 16.47 ms and unpause in 4.73 ms, then returned a timeout on restart at ten seconds. A fresh inspection showed that Docker had restarted the container. The transport had made an exception for external stop only. Restart also waits for the old process to exit. A retry at this point could interrupt a healthy replacement.

On `4cbcdad6`, the same typed commands on the same disposable B container returned success in 23.01 ms, 8.80 ms and **10.150 s**. Stop took 10.045 s and start took 54.33 ms. Each subsequent inventory matched the expected state. Ten parsed log lines all had timestamps and the expected workload marker. Two live statistics samples and 39 events decoded successfully. A still had 64 running containers and the reference container's start timestamp was unchanged.

The typed client now gives stop and restart 60 seconds for either transport. Start, pause, unpause and ordinary requests keep their original ten seconds. This only changes the response deadline. It sends no stop interval, retry or extra command. The deadline test covers all five actions. The socket identity test still rejects replacement. A custom grace period beyond the deadline can still leave the final state unknown. The client test exercised the same external transport used by the GUI, without driving destructive UI controls or touching the owner's managed engine.

## Release client coverage check

The actual Rust client at `4cbcdad6` then replayed `dashboard_sample_from(false, true, offset)` on A with a new listing for each round. B's private endpoint was outside the probe sandbox. The first two-round pass yielded 28 distinct identities with a fixed offset and 52 with rotation. A second run reversed strategy order and took three rounds apiece. [Detailed results](results/docker-client.csv) include starts, CPU and memory contributors and durations.

| Three rounds | Starts | Returned | Cumulative distinct IDs | Time per round |
|---|---|---|---|---|
| Fixed | 35 / 39 / 33 | 27 / 31 / 25 | 27 / 31 / 31 | 8.006 / 8.005 / 8.006 s |
| Rotating | 35 / 34 / 33 | 27 / 26 / 25 | 27 / 53 / 64 | 8.005 / 8.010 / 8.005 s |

All reported rows in this pass supplied both CPU and memory. The slower response rate than the Python run makes the third cohort important. At exit, the VM configuration, inventory counts and all 65 disposable labels were checked again. Only the private `mh170` instance was stopped and removed. The test results, configuration and captures were retained on the host.
