# M6-17 · Three native workspaces for Marsa

**Proposed for owner review.** The [earlier studies](../README.md#alternatives-and-review-history) at `dd438d16bd80d8cc8f5cc9f5e3986d695aeaf05d` explored resource presentation. V2 holds that variable steady. Each design can host a grouped table, cards, list or project tree. Compare the same ten synthetic services at 1440 × 900 logical pixels and 2× scale, comfortable rows, default text and Marsa Coral. Relative ages can advance between captures.

**Recommendation · B, Studio.** Find the running service with a failed check. In Studio, the labelled destinations establish engine scope, the count at the end of the tab row leads directly to the failure, and the entire collector tag fits. The contrast between the indigo navigation area and the reading surface also keeps the hierarchy intact with a dense table. The rail has more visual weight than Lagoon's. [Studio also costs a little more in some measured operations](performance.md). Long-session comfort remains a design judgement pending user testing.

| A · Lagoon | B · Studio | C · Tide |
|---|---|---|
| ![Lagoon light](lagoon-en-light.jpg) | ![Studio light](studio-en-light.jpg) | ![Tide light](tide-en-light.jpg) |
| ![Lagoon dark](lagoon-en-dark.jpg) | ![Studio dark](studio-en-dark.jpg) | ![Tide dark](tide-en-dark.jpg) |
| ![Lagoon Arabic light](lagoon-ar-light.jpg) | ![Studio Arabic light](studio-ar-light.jpg) | ![Tide Arabic light](tide-ar-light.jpg) |
| ![Lagoon Arabic dark](lagoon-ar-dark.jpg) | ![Studio Arabic dark](studio-ar-dark.jpg) | ![Tide Arabic dark](tide-ar-dark.jpg) |

These are scaled copies of the macOS windows. The following strips use the native renderer without system window controls. All three have the same cards in A, B, C order.

![Same card mode across three shells](cards.jpg)

## Composition and critique

- **Lagoon** borrows the soft surround, ample margins and one dark focal area from the payment reference. An icon rail leaves room for a rounded sheet and an interactive inventory legend. The ring encodes actual lifecycle counts. Check health separately through Needs attention. The ring can draw attention away from a failure and one long tag elides. The legend yields its space as the window narrows.
- **Studio** takes the project reference's underlined navigation, coloured project marks and restrained depth. Commands sit with the engine, away from the local query. A stable edge and a quiet canvas keep the coloured marks, lifecycle and warning labels distinct. Light cards have a single shadow. Dark cards use a fine rule. The sidebar takes more space than an icon strip.
- **Tide** puts both navigation groups above a wide sheet. A warm-to-lilac native gradient and two static curves echo the span of Manta. Muted bands and a small segmented running ratio help scan between projects. This is the most distinctive silhouette and gives long names the most room. The broader card colours can compete with status and compact windows lose destination labels.

The references informed hierarchy, spatial rhythm and colour harmony. The [approved Manta artwork](../../reference/brand.md) stays intact. All three keep IBM Plex Sans, Sans Arabic and Mono, a 28 px title, 16 px project labels, 15 px service names and independent technical text direction. No financial widgets, decorative metrics, wallpaper assets or continuous animation.

## One implementation

[Desktop](../../../crates/marsa-gui/src/desktop/mod.rs) owns the route, window, engine scope, commands, locale, appearance and overlays. [Navigation](../../../crates/marsa-gui/src/desktop/sidebar.rs) composes the same destinations into a rail or horizontal groups. Use the [page header](../../../crates/marsa-gui/src/screens/workspace.rs) for identity, matching count and one action slot. A future page supplies local tools and a bounded scrolling body. Selection replaces creation in place. Search, project scope and the eligible lifecycle action stay near the work. Secondary click and overflow open the same menu. Removal retains the target review and force acknowledgement.

[Containers](../../../crates/marsa-gui/src/screens/containers/list.rs) builds one projection with endpoint-local project counts before filtering. Both [project and row components](../../../crates/marsa-gui/src/screens/containers/list/reference.rs) and [lifecycle controls](../../../crates/marsa-gui/src/screens/containers/list/lifecycle.rs) use these summaries. Running and failing health can coexist. An unhealthy member stays counted when search hides it. Totals aggregate the project counters, avoiding another inventory health decode. The native ring can switch to a percentage for large totals while the legend retains the exact values. The shared contract and responsive thresholds live in [DESIGN.md](../../../DESIGN.md). [Governance](../../../AGENTS.md#desktop-design-governance) requires matched comparisons.

## Reproduce and personalise

Use the [native qualification harness](../../../tests/bench/README.md#desktop-design-review) on Apple silicon. Each command uses an isolated home, a disposable socket path and a synthetic inventory. No live service runs. Lifecycle edits are in memory. Creation and engine-dependent detail operations are limited by the fixture.

```sh
./tests/bench/review.sh interactive ar-light studio
./tests/bench/review.sh interactive en-dark lagoon
./tests/bench/review.sh interactive ar-dark tide
./tests/bench/review.sh gallery en-light
```

1. Try ⌘F and search for `observatory-grafana-1`. Find the remaining project warning. Clear search and select Unhealthy. Use ⌘K and Escape, then Shift-select rows and narrow the result. Check the hidden count and cancel removal.
2. Try ⌘B and ⌥⌘A. Change design while retaining the table, then compare cards. Select 48 or 36 px rows independently. Toggle labels and ports, age or short ID. At 960 × 600 the comfortable table stacks the image beneath the name. Width constraints preserve saved preferences.
3. Try System, light, dark, Ocean, Fern or Violet. Enter a partial hex code and verify Apply is disabled. Supply six digits for accent and background. Reverse or soften the native gradient, or choose Tint or Solid. The first stop mixes up to 8% of the chosen colour. Content stays opaque. Status, destructive actions, ANSI, provider marks and chart colours retain their own meanings.
4. Escape restores the previous settings. Reset restores visual defaults and retains language. Apply atomically saves the validated, versioned profile in `target/qualification/appearance-v2.json` with a 4096-byte limit. Omit the design argument to reopen saved preferences. An explicit design seeds navigation, language and theme. A fresh preview starts in Lagoon. Production settings and the V1 file are separate.

![Appearance, custom inputs, Fern and reverse gradient](presets.jpg)

## Native review record

V1 and V2 Studio with the same inventory, in that order.

![V1 project table and V2 Studio](comparison.jpg)

Studio cards across three builds and the final refinement, in reading order.

![Card hierarchy and health through the iterations](iterations.jpg)

| Build | Observed in the running application | Change in the next build |
|---|---|---|
| 1 · 396 renders | Extra state controls competed with the legend. Cards lost image identity and health. Tide crowded the final row. | Simplify filtering, separate warning from lifecycle, restore tags and status on cards, refine the curved header and menu targets. |
| 2 · 396 renders | The large inventory fraction squeezed the ring. Card outlines competed with shadows. The final row still needed space. | Show the percentage for large counts, trim insets, refine tab emphasis and add gradient controls. A 4.46 contrast failure led to the bounded mix. |
| 3 · 420 renders | Independent review found project context missing on cards, narrow name and image truncation, an offset project tile with redundant elevation and stale documentation. | Reuse the running ratio and warning, stack narrow identity, align the tile, use one depth cue and synchronise documentation. |
| Final · 428 renders and 12 live windows | A second review of 40 fresh views found the four corrections resolved. The full-resolution windows retain all ten rows and separate health in both scripts. | Keep the trade-offs above visible to the owner. Approval is pending. |

A final two-process preference test caught a moving pointer target. Selecting Reverse inserted a checkmark and moved Softer. Both now use the fixed 148 px preset width. The gallery clicks both controls on and off at constant positions in all four variants. A separate qualification probe rejected a partial colour, saved two custom colours and both gradient options in Tide, reopened them in a fresh process and verified reset. Rebuilding changed only the 28 editor captures. The other 400 renders remained byte-identical. The recording predates this small adjustment.

## Evidence and open limits

- [Application audit](../audit.md), [dialog ledger](../overlays.md) and [prior performance study](../performance.md) remain available. The audit distinguishes rendered fixtures, source inspection and blocked live paths. The original local package remains separate.
- The gallery covers four variants, minimum and laptop widths, larger type, focus return, keyboard navigation, context actions, range and hidden selection, status and project filters, cancellation, invalid settings and pointer reset. Coverage includes 107 native scenes per language and appearance combination. The macOS display limited the widest real window to 1728 × 1010 logical pixels.
- Local final runs passed formatting, Cargo check, Clippy for workspace and preview with warnings denied, locked workspace tests (619 passed, 48 ignored), preview library tests (49 passed, overlapping coverage), 100 native snapshots across 25 fixtures, 53 brand files and release build. Native gallery completed successfully with a macOS diagnostic, `Context leak detected, CoreAnalytics returned false`. Its cause remains open. The runs do not establish absence of leaks.
- [Measured changes and raw results](performance.md) include fresh V1 controls, idle variability and the costs of the additional structure. Live VM operations, VoiceOver order, increased contrast, reduced motion, external ultrawide displays, OS-cold starts and 72-hour behaviour remain unqualified. The local video joins two recordings of the same binary to retain the final editor changes.
- The review remains on Draft #170 above #168. Only the opt-in shell and Containers reference are in scope. The owner can approve Studio, request refinements, choose another proposal, combine elements or reject these directions. [Migration and qualification](../README.md#acceptance-and-migration-order) remain gated. M6-18 has not started.
