# Marsa platform icons

<img src="png/marsa-128.png" width="96" alt="Marsa app icon">

The [Manta mark](../brand/manta.svg) sits on an ink tile. The compact and tiny cuts increase the visible area and eye size. Use the nearest supplied size for the target display scale. Resizing the 1024 px version to 16 px loses the eyes.

| Target | Resource | Use |
|---|---|---|
| macOS | [Marsa.icns](Marsa.icns) | The [bundle task](../../xtask/src/bundle/resources.rs) checks this file against [SHA256SUMS](SHA256SUMS). The [plist](../../packaging/macos/Info.plist) uses the same case-sensitive filename. |
| Windows | [Marsa.ico](Marsa.ico) | Ten PNG frames from 16 to 256 px in one file |
| Linux and desktop launchers | [app.svg](app.svg), [PNG sizes](png) | 16, 20, 24, 32, 40, 48, 64, 96, 128, 192, 256, 512 and 1024 px |
| Template art | [MarsaTemplate.svg](tray/MarsaTemplate.svg), [1×](tray/MarsaTemplate.png), [2×](tray/MarsaTemplate@2x.png) | Alpha mask for monochrome surfaces. The daemon still uses live engine-state symbols. |
| Web | [SVG favicon](web/favicon.svg), [ICO fallback](web/favicon.ico), [Apple touch icon](web/apple-touch-icon.png), [manifest](web/site.webmanifest) | Serve the web folder alongside the png folder. The manifest references the 192 and 512 px icons and an opaque [maskable tile](web/maskable-512.png). |

The Mac resource pairs 16, 32, 128, 256 and 512 pt with 1× and 2× PNG payloads. The [exporter](../brand/export.mjs) builds the container and inventories from the same pixels as the PNG set. These files support future clients as well as the current macOS package. Platform availability follows the [release plan](../../docs/14-future-platforms.md).

Follow the [brand verification steps](../../docs/reference/brand.md#verification). On macOS, expand the icon into a fresh temporary directory before reviewing the bundle.

```sh
out="$(mktemp -d)"
iconutil -c iconset -o "$out/Marsa.iconset" assets/icons/Marsa.icns
sips -g pixelWidth -g pixelHeight "$out/Marsa.iconset/"*.png
```

Inspect the small and large representations. Confirm the assembled app resolves the custom icon in Finder and the Dock before shipping.
