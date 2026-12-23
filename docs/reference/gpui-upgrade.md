# Upgrade GPUI and gpui-component together

Marsa's native macOS GUI uses gpui-pre 0.3.16 and gpui-component 1.1.0. Both
application pins are in the workspace manifest. The
[vendored source tree](https://github.com/nasraldin/marsa/tree/main/third-party/gpui)
contains the checksum-verified crate releases followed by the compatibility
commits, recorded in `UPSTREAM.tsv` with each registry archive's SHA-256
digest. The sources live directly in the main repository under
`third-party/gpui`; a fresh clone needs no extra initialization step.

1. Read the released GPUI and Component source for the matching revisions.
   Verify each crate archive against the crates.io checksum and preserve its
   upstream licence and notices.
2. Import those releases into `third-party/gpui` and replay the
   documented fixes. Remove a patch when the released upstream source contains
   an equivalent fix. Update the workspace pins and lockfile together.
3. Run both locked audits with the existing workspace policy.

   ```sh
   cargo deny --locked check
   cargo deny --locked --target aarch64-apple-darwin check
   audit_metadata=$(mktemp)
   python3 .github/scripts/audit-path-dependencies.py metadata > "$audit_metadata"
   cargo deny --locked --metadata-path "$audit_metadata" --config deny.toml check -D warnings advisories
   rm -- "$audit_metadata"
   ```

4. Run workspace tests and clippy. Open the native shell and verify closure
   exits the process. Recheck English light, English dark, Arabic light, and
   Arabic dark. Re-run keyboard, Arabic caret and selection, live IME, and
   VoiceOver qualification before releasing a new pin.

RustSec skips path packages in its default scans. The supplemental check uses
the exact resolved graph and source manifest to audit the original published
versions. Scheduled Cargo Audit also checks those versions against the
unchanged RustSec requirements.

The built-in code editor keeps its scrollbar and overview ruler in the
technical text flow inside right-to-left interfaces. This prevents the track
from covering YAML, code, or line numbers.

The native macOS graph retains the CoreText font backend, the Metal renderer,
and AccessKit. The Component branch keeps Linux, Windows, and web dependencies
behind explicit features for future work on those platforms. The unfiltered
audit still checks the full resolved Marsa workspace.

The CoreText backend applies the OpenType `wght` axis after FontKit selects a
face from a bundled family. FontKit's in-memory source loads the Raleway
variable font at its Thin default. The Marsa native typography test checks
that the selected font resolves to the Regular metrics and that Medium and
Semibold resolve to distinct faces. It also covers bundled static fonts and
the System terminal font.

The date components use Jiff civil dates and date-times and retain the default
date formats and calendar behavior. Jiff's civil date range is ±9,999 years
and some custom format directives differ from Chrono. The LSP URI adapter
preserves the original spelling of valid references. The HTML renderer uses
the maintained html5ever parser with a private tree adapter.

DataTable scopes its accessibility root to the table state entity. Keep this
identity stable across redraws and focus changes while allowing multiple tables
in one window. The native `component_render` test verifies both properties.

In-app toast dismissal stays visible and keyboard reachable. Its accessible
name is localized, and toast placement follows the interface direction.

## M6-15 evidence

The production graph uses [Zed revision 344bcda](https://github.com/zed-industries/zed/tree/344bcda06a42124147911e689684d48a8853ef6b)
and [Kit revision 69b14e8](https://github.com/longbridge/gpui-kit/tree/69b14e8f8481e4e675b179c38dfff33e29b304f5).
The Component port uses Marsa’s patched engine and retains the limited HTML
tree, AccessKit, CoreText, Metal and keyboard-accessible toast controls.
The generated Metal header matched the new Apple crate byte for byte.
Upstream Jiff support replaces the calendar patch. The new placement API
handles track geometry. Marsa selects the inline end for ordinary controls
and preserves the technical flow for the code editor.

Window creation is asynchronous. Dock and notification requests share an
in-flight workspace open. Notification routing waits for the desktop, and
a detached terminal whose owner disappears closes its new window. Only
the snapshot feature exposes synchronous creation of hidden test windows.

Component now supplies the Copy message. Correcting the ComboBox lookup
removes the last English override. The builder compares every Arabic key and
placeholder against the upstream English catalog. All 100 native component
snapshots passed on Apple silicon after review of checkbox alignment and
contrast, dialog keyboard focus, toast spacing and Arabic menu alignment.
The keyboard, direction and native typography tests passed.

The separate `spikes/gpui-rtl` project measures stock Kit 1.1.0 with its
published GPUI 0.3.0 engine. The four-variant controls, locale and text
probes passed, as did Arabic caret movement, pointer placement, composition,
grapheme deletion, and the hidden native window close and process exit check.
The stock probe does not ship. Applying the workspace advisory policy to its
full cross-platform graph still flags five unmaintained packages, namely
`paste`, `ttf-parser`, `zvariant`, `zvariant_derive` and `zbus_names`.
Its separate licence file records the Windows font backend and the file
watcher’s hash dependency. Neither is in the application graph.

Before release, repeat interactive keyboard, live IME and VoiceOver checks
in the desktop app. The hidden-window probes cover only automated cases.
