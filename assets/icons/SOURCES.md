# Interface icon sources

## Nota logo

The Focus logo is original Nota artwork. The concept was created with the
built-in imagegen tool and redrawn as flat SVG geometry for production.
The mark has a note silhouette, one open writing line, and an amber corner.
See the [brand toolkit](../../docs/brand-toolkit.md#application-icon-assets)
for the source variants, exports, and generation prompt.

## Interface controls

The interface uses Lucide outlines. The files in `ui/` are copied unchanged
from the icon set bundled with the `gpui-kit-assets` 0.12.0 crate, and
`crates/nota-gui/src/theme.rs` embeds them in the binary. GPUI draws each one
in the current text color.

The files are `panel-left`, `plus`, `sliders-horizontal`, `pin`, `pin-off`,
`trash`, `bold`, `italic`, `heading-2`, `list`, `link`, `strikethrough`,
`list-checks`, `table`, `window-close`, `window-minimize`, `window-maximize`,
and `window-restore`. The title bar that Nota draws on a client-decorated
Linux window uses the four `window-` files. The ISC and applicable Feather MIT
licenses are in `lucide-LICENSE.txt`. Keep the license with redistributed icons.
