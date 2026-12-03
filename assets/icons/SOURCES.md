# Interface icon sources

## Nota logo

The Focus logo is original Nota artwork. The concept was created with the
built-in imagegen tool and redrawn as flat SVG geometry for production.
The mark has a note silhouette, one open writing line, and an amber corner.
See the [brand toolkit](../../docs/brand-toolkit.md#application-icon-assets)
for the source variants, exports, and generation prompt.

## Interface controls

The files in `ui/` are copied unchanged from the icon set bundled with the
`gpui-kit-assets` 0.12.0 crate, and `crates/nota-gui/src/theme.rs` embeds them
in the binary. GPUI draws each one in the current text color.

The controls use Lucide outlines. The files are `panel-left`, `plus`,
`sliders-horizontal`, `pin`, `pin-off`, `trash`, `bold`, `italic`,
`heading-2`, `list`, `link`, `strikethrough`, `list-checks`, and `table`. The
ISC and applicable Feather MIT licenses are in `lucide-LICENSE.txt`.

The title bar that Nota draws on a client-decorated Linux window uses
`window-close`, `window-minimize`, `window-maximize`, and `window-restore`.
These four are not Lucide icons. They are GPUI Kit's own icons, and the crate
that bundles them is licensed under Apache-2.0. That license is in
`gpui-kit-LICENSE.txt`.

Keep each license with its redistributed icons.
