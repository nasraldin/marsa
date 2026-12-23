# Marsa · مرسى | Engine status artwork

[Preview one cycle and stop in both languages and appearances](../proofs/status.gif) · [Brand guide](../../../docs/reference/brand.md) · [Static logos](../logo)

The Manta ray signals the **local engine** state. The outlined name stays still. For a static product logo, use the complete logo from `assets/brand/logo`. For the name alone, use [wordmarks](wordmarks). Never recreate the lettering with a UI font.

## Pick the state

Follow the [desktop state labels](../../../crates/marsa-gui/src/desktop/status.rs). An idle engine can still be running. Whether the window is active is a separate question.

| Engine state and motion policy | Desktop ray | Web suffix |
|---|---|---|
| Ready or Idle, visible and active, animation allowed | [Animated colour WebP](desktop/expanded/manta-running.webp) | `running.svg` |
| Ready or Idle, Reduce Motion, background or motion budget expired | [Still colour PNG](desktop/expanded/manta-rest.png) | `rest.svg` |
| Stopped | [Still grey PNG](desktop/expanded/manta-stopped.png) | `stopped.svg` |
| Starting, booting, stopping, paused, failed or unavailable | Keep the ray still and retain the specific status label and symbol | Use a still asset with the specific state |

Never infer engine state from the active route, number of containers or a remote provider. Preserve the localized state label and status indicator. Expose the name and current state once to assistive technology. Keep editable workspace names as text. Leave other providers’ marks unchanged.

## Desktop

Use paths relative to this folder. Choose one size for the visible slot. Each desktop WebP has 40 transparent frames at 85 ms per frame, looping every 3.4 seconds. All three states share the same canvas.

| Placement | Directory | Logical size | Raster pixels |
|---|---|---|---|
| Expanded ray | [desktop/expanded](desktop/expanded) | 52 × 44 | 104 × 88 |
| Adjacent name | [desktop/name](desktop/name) | 84 × 44 | 168 × 88 |
| Compact ray alone | [desktop/compact](desktop/compact) | 44 × 44 | 88 × 88 |
| Small ray alone | [desktop/small](desktop/small) | 32 × 32 | 64 × 64 |

| Surface | English name | Arabic name |
|---|---|---|
| Light, Ink lettering | [en-light.svg](desktop/name/en-light.svg) | [ar-light.svg](desktop/name/ar-light.svg) |
| Dark, white lettering | [en-dark.svg](desktop/name/en-dark.svg) | [ar-dark.svg](desktop/name/ar-dark.svg) |

The full row measures **136 × 44**. The desktop name includes optical spacing. Use a zero gap and keep both image sizes fixed. Place the ray first in the locale-aware row. English puts it before the name on the left and Arabic puts it before the name on the right. Never mirror either drawing. For a bitmap fallback choose the adjacent `@2x.png` at the same logical size.

### GPUI integration

1. Register the selected desktop files with `include_bytes!` in the [embedded image catalogue](../../../crates/marsa-ui/src/assets.rs). Repository paths are separate from application keys. For example, map `marsa/status/expanded/manta-running.webp` to `../../../assets/brand/status/desktop/expanded/manta-running.webp` relative to that Rust file. Map the two still states and the four names the same way. Keep the web assets and review GIF out of the app bundle.
2. Use the local engine state and the window motion policy to choose `ray_key`. Resolve `name_key` from locale and surface only. Use the [GPUI image loader](../../../third-party/gpui/gpui-pre-0.3.16/src/elements/img.rs) with a stable element ID unique to this slot. It decodes animated WebP and renders SVG as a single frame.
3. Keep the accessible label on the enclosing [sidebar](../../../crates/marsa-gui/src/desktop/sidebar.rs) control. Define the image row and sizes once in `marsa-ui`. The example assumes both keys are registered and typed as `&'static str`.

```rust
use crate::direction::row_for as row;
use gpui::{InteractiveElement, ParentElement, Styled, img, px};

row(locale)
    .w(px(136.)).h(px(44.))
    .child(img(ray_key).id("sidebar-manta").w(px(52.)).h(px(44.)).flex_shrink_0())
    .child(img(name_key).w(px(84.)).h(px(44.)).flex_shrink_0())
```

4. Swap only the ray. Remove any whole-logo translation or greyscale filter. Do not add a second animation timer. Respect `cx.reduce_motion()` and any existing inactivity cutoff. Return to the still colour asset when animation is suppressed.

## Web

The [web folder](web) has complete transparent logos named `{en,ar}-{light,dark}-{running,rest,stopped}.svg`. Each includes the ray and the name. For a standalone ray use `manta-*.svg` or the WebP and PNG equivalents. Use the browser’s reduced-motion preference as well as the app’s motion setting.

For a running engine on a light Arabic page, a caller can use the following markup from this directory. A visible label already names the product and state. When stopped, replace the entire picture with [ar-light-stopped.svg](web/ar-light-stopped.svg) and update the label so the running source cannot override it.

```html
<picture>
  <source media="(prefers-reduced-motion: no-preference)" srcset="web/ar-light-running.svg">
  <img src="web/ar-light-rest.svg" width="136" height="44" alt="">
</picture>
<span lang="ar" dir="rtl">مرسى، المحرّك قيد التشغيل</span>
```

## Review

Run the [export checks](../../../docs/reference/brand.md#verification). Check both locales on both surfaces, stop and restart, reduce motion, background the window and collapse the sidebar. Confirm the name keeps its position and colour, status stays readable, and keyboard focus remains visible. Use the [generation instructions](../../../docs/reference/brand.md#source-and-regeneration) to change artwork at its source.
