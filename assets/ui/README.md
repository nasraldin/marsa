# Desktop workspace assets

[Manta](manta.png) is the transparent 128 px image for square GPUI slots. Use
`img(marsa_ui::MARSA_MARK)` at the existing logical size. The image contains
its own clear space. See the [brand guide](../../docs/reference/brand.md)
for generating the optimized small mark from the vector source.

For an outlined product name or an engine status indicator use the
[Manta desktop assets](../brand/status/README.md#desktop). The guide covers
embedding, logical dimensions, locale order and reduced motion. Keep the
name in its original theme colour when swapping the ray.

External providers keep their own artwork and colours. Load `docker.svg`,
`docker-stack.svg`, `podman.svg`, `argocd.svg`, `incus.svg`, `k8s.svg`,
`watchtower.svg` and `mcp.png` with `img`. Tinting through `Icon` or
`text_color` would hide the provider identity.

The workspace backdrops preserve the original blue option from the
[light Overview](https://www.figma.com/design/iXC1vWPKBgY2B6kDQVxI9W/Marsa-Desktop?node-id=51-53176)
and [dark Overview](https://www.figma.com/design/iXC1vWPKBgY2B6kDQVxI9W/Marsa-Desktop?node-id=51-53567).
[The desktop](../../crates/marsa-gui/src/desktop/background.rs) substitutes
the active colour in both SVG glows for Coral and the other custom accents.
The two PNGs are the fast path for the original blue option.

To regenerate only those backdrops, run from the repository root with librsvg.

```sh
rsvg-convert --width 1280 --height 800 assets/ui/workspace-light.svg -o assets/ui/workspace-light.png
rsvg-convert --width 1280 --height 800 assets/ui/workspace-dark.svg -o assets/ui/workspace-dark.png
```
