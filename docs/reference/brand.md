# Marsa · مرسى

**Manta is the product mark.** Use it for the app, its local container engine, documentation and release artwork. The owner selected the coral ray with an apricot underside and ink eyes in [D-041](../15-decisions.md#d-041-adopt-the-manta-identity). The logo identifies Marsa even when the user changes their accent colour.

| | Light surfaces | Dark surfaces |
|---|---|---|
| English | ![Marsa on light](../../assets/brand/proofs/en-light.png) | ![Marsa on dark](../../assets/brand/proofs/en-dark.png) |
| العربية | ![مرسى على خلفية فاتحة](../../assets/brand/proofs/ar-light.png) | ![مرسى على خلفية داكنة](../../assets/brand/proofs/ar-dark.png) |

## Choose the asset

| Placement | Files |
|---|---|
| Repository header and bilingual pages | Stacked [light](../../assets/brand/logo/bilingual-light.svg) or [dark](../../assets/brand/logo/bilingual-dark.svg) |
| English documentation | Horizontal [light](../../assets/brand/logo/en-light.svg) or [dark](../../assets/brand/logo/en-dark.svg) |
| Arabic documentation | Horizontal [light](../../assets/brand/logo/ar-light.svg) or [dark](../../assets/brand/logo/ar-dark.svg) |
| Mark alone | Full-colour [SVG](../../assets/brand/manta.svg) or [transparent PNG](../../assets/brand/manta.png) |
| One-colour printing and masks | [Ink](../../assets/brand/manta-ink.svg) or [white](../../assets/brand/manta-white.svg), with transparent eye cutouts |
| Static square slots in setup, About and the local environment picker | [Square transparent PNG](../../assets/ui/manta.png) via `marsa_ui::MARSA_MARK` |
| Product name on its own | [English and Arabic outlines](../../assets/brand/status/wordmarks) for light and dark backgrounds |
| Engine status in an expanded or compact sidebar | [Desktop layers](../../assets/brand/status/README.md#desktop) with a moving or still ray |
| Engine status on the web | [Complete SVGs and transparent alternatives](../../assets/brand/status/README.md#web) |
| App launcher, installer, tray or favicon | [Platform icons and web manifest](../../assets/icons/README.md) |
| Repository social preview | [1280 × 640 PNG](../../assets/brand/social.png) |

Each [combined logo](../../assets/brand/logo) has matching SVG and PNG versions. The suffix describes the **background**. The dark version has white lettering. Use the transparent SVG where possible and the PNG for tools that require a bitmap. Use a theme-aware `picture` element as in the [repository header](../../README.md).

- Preserve the original proportions and raised wing. The Arabic layout places the mark at the start of the line and keeps the ray facing the same way.
- Leave at least one eye-height of clear space around the artwork. Use the mark alone when a horizontal logo would be narrower than 128 px or a bilingual logo narrower than 160 px. Use the dedicated tiny icon at 16 px.
- Give a standalone logo the accessible name **Marsa** or **مرسى**. Use empty alternative text if an adjacent label already names it. Keep live interface text in the [bundled fonts](../../assets/fonts/README.md).
- Keep the colours flat. Avoid stretching, outlining, changing eye placement or adding effects. Use external engine artwork for Docker, Podman and other contexts. Keep engine state legible through text and status symbols.

## Name and engine status

The illustrated name is part of the logo. Use **Marsa** in English and **مرسى** in Arabic as supplied SVG paths. Keep their curves, spacing and proportions even when the user selects another interface font. Use Ink on a light surface and white on a dark one. Keep ordinary text, including environment names and accessible labels, in the localization system.

Use the [status artwork](../../assets/brand/status/README.md) only where a local engine state is shown. In the expanded layout the first 52 × 44 logical pixels at the start of the row belong to Manta. The next 84 × 44 hold the outlined name. The files already include the gap. The name stays in place when the active ray swims or becomes a static grey ray on stop. With Reduce Motion, the running ray stays still in colour. Preserve a separate state label.

[Open the animated comparison](../../assets/brand/proofs/status.gif) to check English and Arabic on both surfaces. The GIF is a review aid. Use the dedicated runtime assets in the product.

## Colour roles

![Coral, Apricot and Ink swatches](../../assets/brand/palette.svg)

| Fixed artwork token | sRGB | Use |
|---|---|---|
| `BrandCoral` | `#FE7550` | Wings and face |
| `BrandApricot` | `#FECC8B` | Fold under the wings |
| `BrandInk` | `#08152A` | Eyes, light-surface lettering and launcher tile |

The vector artwork uses the median colours of the approved illustration. Its coral is too light for small white text. Use the following [semantic roles](../../crates/marsa-ui/src/tokens/color.rs) for the default accent.

| Role | Light | Dark |
|---|---|---|
| `AccentDefault`, `AccentFocus` | `#A4361D` | `#FFA385` |
| `AccentHover` | `#93301A` | `#FFB097` |
| `AccentPressed` | `#832B17` | `#F19275` |
| `AccentSubtle` | `#FFEDE6` | `#473C46` |
| `TextOnAccent` | `#FFFFFF` | `#06203A` |
| `BgSurface` | `#F4F7FC` | `#101827` |
| `TextPrimary` | `#171C2B` | `#EFF2FA` |

Use the [desktop theme](../08-gui.md#design-tokens) for buttons, links, keyboard focus and selection. Error, warning, success, destructive controls, chart categories and ANSI output retain their semantic roles. An explicit saved accent overrides the default. Older settings that omitted blue now inherit Coral. The Blue choice restores the original appearance.

The [JSON palette](../../assets/brand/colors.json) supplies the [CSS custom properties](../../assets/brand/colors.css) for documentation and web work. The CSS follows system appearance unless `data-theme="light"` or `data-theme="dark"` is set. For example, pair `var(--marsa-accent)` with `var(--marsa-on-accent)`. Desktop code reads typed tokens and loads no CSS or JSON at runtime.

## Source and regeneration

The [Manta vector](../../assets/brand/manta.svg) and the outlined [English](../../assets/brand/wordmark-en.svg) and [Arabic](../../assets/brand/wordmark-ar.svg) wordmarks preserve the selected drawing without a font dependency. Change the sources only for an approved identity update. Keep the named body, fold and eye geometry available to the [exporter](../../assets/brand/export.mjs). Update the palette and Rust roles together.

The [motion source](../../assets/brand/status/motion.mjs) reads the same Manta paths. Static and animated logos share their placement and lettering through the [main exporter](../../assets/brand/export.mjs). Never edit the generated variants individually.

For regeneration only, use Node, Inkscape 1.4 on the path and sharp 0.35.6. From the repository root the following installs sharp into a temporary tools directory. The app and routine checks need no graphics tools or npm install.

```sh
tools_dir="$(mktemp -d)"
npm install --prefix "$tools_dir" --no-save --package-lock=false sharp@0.35.6
NODE_PATH="$tools_dir/node_modules" node assets/brand/export.mjs --write
```

Inspect both checksum inventories after exporting. A different renderer version can change raster bytes.

## Verification

```sh
node assets/brand/export.mjs --check
node --test xtask/docs-check/brand.test.mjs
(cd assets/brand && shasum -a 256 -c SHA256SUMS)
(cd assets/icons && shasum -a 256 -c SHA256SUMS)
cargo test --locked -p marsa-core -p marsa-ui -p marsa-l10n
```

The documentation tests check derived vectors and CSS, PNG dimensions, icon containers, wordmark paths, motion timing and both inventories. Rust tests compare the exported palette against the actual desktop colours and exercise contrast and saved accents. Review the four proofs above, the motion preview and the 16 and 32 px icons after every change.

On an Apple silicon Mac, check first launch, About, sidebar and local engine selection in both languages and themes. Use the keyboard to switch accents, restore Coral, reopen the app and confirm focus stays visible. Verify the [packaged icon](../../assets/icons/README.md). The proofs above show the brand artwork only. Native window snapshots and keyboard checks use the [desktop test process](../13-testing-and-benchmarks.md#gui-tests).
