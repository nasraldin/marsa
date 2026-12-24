# How a window gets current data

[Review index](README.md) · [Startup, shutdown and reconnection](engine-lifecycle.md) · [V3 layout extension procedure](../architecture.md) · [Table and Cards](../resources.md)

## Ownership and invalidation

```mermaid
flowchart TD
    Session["Application session and weak window handle"] --> Desktop["Desktop per open workspace"]
    Desktop --> Services["Window services and store subscription"]
    Services --> State["AppState snapshots"]
    Desktop --> Selection["Environment and route"]
    Desktop --> Options["Applied preferences or live draft"]
    Options --> Policy["Registry resolves one design policy"]
    Policy --> Shell["Navigation and layout of existing children"]
    Desktop --> Resources["Containers and resource entities"]
    Selection --> Resources
    State --> Resources
    Resources --> Ordering["Inventory and query projection"]
    Ordering --> Mode{"Presentation"}
    Mode --> Table["Virtual table"]
    Mode --> Cards["Virtual grid"]
    Resources --> Actions["Selection, details and confirmation target"]
    State --> Overview["One Overview per Desktop"]
    Selection --> Overview
    Policy --> Overview
    Overview --> Shell
    Table --> Shell
    Cards --> Shell
```

The [registry](../../../../crates/marsa-gui/src/screens/workspace/layouts.rs) resolves Lagoon, Studio, Tide or Harbor. The current policy and direction are GPUI app globals in a single-workspace process. The selector uses small local drawings. Changing design updates presentation on existing entities. Neither the selector nor a hidden design owns a store, command queue, Docker session, chart timer or event reader. An independently themed second window would require a different policy scope. The named test descriptor exercises replacement without adding a product choice.

The [store](../../../../crates/marsa-gui/src/store.rs) publishes immutable maps. Query, order and grouping changes legitimately rebuild the list projection. A design switch preserves resource IDs, selection, dialog targets and the best available scroll anchor. The native switch test counts created entities, key bindings, visible rows, projections and releases. This is stronger than comparing final object addresses alone. It cannot enumerate every task in the process.

## What causes Overview work

```mermaid
flowchart TD
    Input["Selected target and observation plan"] --> Valid{"Same endpoint or managed epoch?"}
    Valid -->|No| Drop["Drop tasks, samples and indexes"]
    Valid -->|Yes| Match{"Same published container map?"}
    Drop --> Build
    Match -->|No| Build["One pass for counts and preview index"]
    Match -->|Yes| Reuse["Reuse counts and project state"]
    Build --> Pins["Scope and pin shortlist"]
    Reuse --> Pins
    Pins --> Draw["Compose visible groups"]
    Input --> Enabled{"Monitoring and either metrics panel?"}
    Enabled -->|Yes| Targets["Up to 48 running IDs from the engine cursor and total eligible"]
    Targets --> Stats["Up to eight concurrent reads with one deadline"]
    Stats --> Active{"Still current and authorized?"}
    Active -->|No| Discard["Ignore result"]
    Active -->|Yes| Publish["Record reading or gap"]
    Publish --> Change{"New point or changed availability?"}
    Change -->|Yes| Draw
    Enabled -->|No| Cancel["Release statistics task and old reading"]
    Cancel --> Draw
```

- [Managed inventory](../../../../crates/marsa-gui/src/desktop/overview.rs) derives lifecycle, health and preview projects in the same traversal. The key is a weak reference to the immutable container map inside the selected target. A live weak reference prevents address reuse and a copy-on-write mutation detaches it. Volume-only changes reuse counts and valid usage. Equal lengths and equal engine epochs do not establish identity. Replacing the map retires usage and image observations. Image results must also match the image map.
- With monitoring off the same index handles stored external inventory. With monitoring on, the external worker projects a new listing off the UI thread and reuses the bounded targets between listings. A missing section can carry previous counts explicitly flagged stale. Measurements never carry into a replacement listing. Two fully missed samples prompt rediscovery. The next complete external response still publishes as a whole.
- The first managed projection and first shortlist for a changed pin set can still take linear work on the UI thread. [Highlights and pin choices](../../../../crates/marsa-gui/src/desktop/overview/dashboard/resources.rs) reuse derived entries until index, environment scope or pins change. The inspector includes at most 32 choices and favours existing pins. A settings change that leaves the target unchanged can reuse its index. Closing Overview releases the large projection. Hiding its live window cancels sampling and clears current readings. Restoring starts fresh work.
- [Resource pages](../../../../crates/marsa-gui/src/screens/resources/projection.rs) use weak identities for the relevant maps and ordered external workspaces. Each active filter and selection has a single projection. A selected detail must match its endpoint before filtering. Either the dedicated local image projection or the shared projection is resident. Both age image rows on the next render after 60 seconds. Volume measurements explicitly invalidate the shared projection. The [uniform list](../../../../crates/marsa-gui/src/screens/resources/rows.rs) measures and builds only the requested range. Rebuilding the underlying projection still costs work on the UI thread.
- [Reports](../../../../crates/marsa-gui/src/screens/system/settings/external_docker/observations.rs) sorts a borrowed managed projection once per source revision. The page owns scrolling, constructs visible rows on demand and prepares the full clipboard only when requested. Target and page generation protect delayed results, including a return to the same page. External responses are still projected per fetch.
- Remaining work per draw includes visible typography, bidi isolation, fit calculations, panel composition, bounded chart paths and sorting up to 48 measured rows. A valid time series point advances even at unchanged amplitude. Repeated empty and failed managed readings do not invalidate the window again. A full inventory replacement, pin reorder, new sample or activity state can justify invalidation. Layout-only changes do not clear user state.

## What the numbers mean

The [client](../../../../crates/marsa-client/src/docker/overview.rs) treats every running container as eligible. The preview takes up to 48 in iteration order, with eight requests at a time, an eight-second budget and a two-second delay after a completed reading. The [disposable engine comparison](live-engine.md) explains the cursor, refresh boundary and limitations. One-shot reports still start at offset zero. The count outside the sample includes work never issued by the deadline. Failed or unusable reads are attempted minus rows with either measurement. CPU and memory count only successful values for that metric. A measured zero is valid. Missing data is excluded from the ranking and marked by a dash in the other column. Ranking and chart each disclose incomplete coverage, including when the other panel is hidden.

A change in the identities contributing to CPU or memory breaks the aggregate line for that metric. The history keeps individual observations and their times. Network rates need counters for the same identity in adjacent readings. Never carry a previous cohort into a new ranking.

The inventory sum is running + stopped (created, exited, dead) + paused + restarting + other. Healthy, unhealthy, starting, no check and unknown are orthogonal. Only explicit positive checks contribute to Healthy. Unhealthy and restarting remain actionable through Attention. Project issues are based on failed exits, restarts and explicit unhealthy results in the source listing, independent of the table search. Missing provider data cannot substantiate a positive health claim. The interface cannot always distinguish a failed provider read from a provider that has no usable statistics.

## Activity, cancellation and receipt

```mermaid
flowchart TD
    Gate{"Selected engine and collection enabled?"} -->|No| Retire["Retire reader, feed and cursor on switch"]
    Gate -->|Yes| Demand{"Visible monitoring, open bell or enabled alert?"}
    Demand -->|No| Stop["Drop worker"]
    Demand -->|Yes| Reader["One health reader per current watch"]
    Reader --> Bound["Keep newest 256, validate every record"]
    Bound --> Current{"Same engine and watch?"}
    Current -->|No| Ignore["Discard reply"]
    Current -->|Yes| Bell["Notification feed and warning badge"]
    Current -->|Yes| Cursor["Health cursor rejects old and future events"]
    Cursor --> OS["Opt-in system notification"]
    Current -->|Overview demand| Hour["One-hour projection"]
    Hour --> Attention["Failure and restart Attention"]
    Hour --> Show{"Recent activity visible?"}
    Show -->|Yes| Five["Up to five rows"]
```

The [watch](../../../../crates/marsa-gui/src/desktop/environment_health.rs) uses 60 seconds for ordinary preview checks and 15 seconds for monitored open history or enabled system alerts. A manually opened bell without monitoring or alerts triggers one read. Only explicitly enabled system alerts keep this reader active in the background. The dedicated Activity page has a separate existing list and suppresses the ordinary preview poll. Owner event subscriptions for application notifications and window state are distinct from Docker history. The startup diagram and reconnection tests cover their ownership.

A [streaming parser](../../../../crates/marsa-client/src/docker/environment_report.rs) keeps only the newest 256 events plus the insertion in progress, using input position to order ties. A malformed tail still fails the read. Replay of one timestamp cannot manufacture a loop. The rule requires three distinct restart or exit times of the same kind for one subject within two minutes. Coarse provider timestamps can undercount genuine simultaneous transitions. A burst larger than the retained window can hide an earlier incident. The bell, activity view and Overview warn of possible missing events at the limit. A provider can truncate earlier, so a smaller response cannot prove completeness. Retention is bounded and provider-dependent. No delivery guarantee is inferred across disconnects.
