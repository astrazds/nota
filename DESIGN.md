# Nota design system

Nota uses a compact Note List, a clear Writing Surface, warm functional accents,
and quiet dialogs. One GPUI window draws the app on Linux, Windows, and macOS.
Preview is a read-only Markdown view of the same Note, drawn in that window.

## Sources of truth

Keep design intent here and exact implementation values in their owners.

| Concern | Owner |
| --- | --- |
| Palette, fonts, and control icons | [theme.rs](crates/nota-gui/src/theme.rs) |
| Window composition | [shell.rs](crates/nota-gui/src/shell.rs) |
| Reading column, Preview, and formatting tools | [editor.rs](crates/nota-gui/src/shell/editor.rs) |
| Width, insets, and stacked Split | [layout.rs](crates/nota-core/src/layout.rs) |
| Notes drawer | [drawer.rs](crates/nota-gui/src/shell/drawer.rs) |
| Dialogs, Settings, Backup, and Storage Recovery | [dialog.rs](crates/nota-gui/src/shell/dialog.rs) |
| Confirmation wording | [product.rs](crates/nota-core/src/product.rs) |
| Markdown Preview source | [markdown_preview.rs](crates/nota-core/src/markdown_preview.rs) |
| Allowed link schemes | [preview.rs](crates/nota-app/src/preview.rs) |
| Bundled fonts | [assets/fonts](assets/fonts) |

Change the source owner and inspect the rendered window.

## Color

Use Warm Capture Yellow for primary actions. Use the softer signal color for
selection, active View Mode controls, and focus. Light Theme uses warm paper
surfaces. Dark Theme has its own palette. Preserve visible borders and readable
text in each theme rather than deriving one by inversion.

`theme.rs` holds both palettes and writes them through the GPUI theme.
Reserve red for destructive actions and errors, and green for success feedback.
Selected Notes must also have a visible non-color cue.

## Typography and reading measure

Use bundled Gelasio for the Note Title, the Write body, and Preview, including
Preview headings. Use Source Sans 3 for controls. Split uses Source Code Pro
for the Markdown editor. Preview code uses the same monospace family.
Write remains a plain Markdown editor even though it uses a reading font.

The shell registers the bundled TrueType files. Preserve the upstream font
licenses in every package. See the [font sources](assets/fonts/SOURCES.md)
for the files and their origins.

Center the reading column while keeping its text left-aligned. The reading
measure is 600 logical pixels. `LayoutFrame` owns the surrounding insets.
Split expands the body area across the available window width. The Note
Title, metadata, and formatting tools keep their centered column.

Use size and weight to establish hierarchy. Keep utility labels secondary to
the Note and avoid decorative letter spacing or a monospace product identity.

## Layout and controls

The **Notes** control opens an overlay drawer without shifting the reading
column. The drawer is 320 logical pixels wide, and it covers the full content
width at 560 logical pixels or below. The editor is unavailable until the
drawer closes. Selecting a Note closes it.

Split divides the body area equally above 560 logical pixels and stacks the
editor above Preview at 560 or below. The narrow side-by-side split runs from
just above 560 through 760.

Keep View Mode controls in one stable editor footer. The drawer footer holds
**Backup** and **About Nota**. Exact dimensions belong in `LayoutFrame`.

Formatting controls sit between Note Metadata and the Markdown body. They
appear only when writing is available. A formatting action replaces the
selected range so the editor keeps its undo history.

Tags appear as links below the Note Title. Selecting a Tag opens Notes with
that filter. The drawer shows the active Tag filter beside **All notes** and
**Pinned**. **Edit tags** opens a comma-separated field with suggestions.
When Tags can be normalized, the drawer shows **Clean up Tags?**.

A notification sits at the top right. It leaves after three seconds or when
dismissed. Storage Recovery is a blocking panel with named actions.

### Recently Deleted

Keep Recently Deleted below the active Note List, separated by a top border.
Its header shows the deleted count and expands the recovery rows. The section
starts collapsed.

Place **Restore** and **Delete** beside each deleted Note. Put **Clear All**
below the rows. Restore is neutral. Destructive actions use the theme's red.
The header remains visible when Recently Deleted is empty. The clear action
appears only when it contains Notes.

## Dialogs and accessibility

About, Settings, deletion, Clear All, Backup, and Backup Import Preview are
panels in the same window. Keep a clear title, readable body, and compact
action row. Give icon-only buttons a tooltip and an accessible name. Cancel
is the default focus for destructive confirmations. Escape closes a panel
the user opened and must return focus to the earlier control. Storage
Recovery has no dismiss.

Use visible focus states. Test with keyboard and pointer in both themes.
Keep Note actions discoverable without hover.

GPUI exposes controls to the platform accessibility tree. A full screen-reader
pass is still open. See the accessibility risk in
[ADR-0013](docs/adr/0013-gpui-single-frontend.md).

## Visual verification

Inspect the window after changing layout or styling. Check wide and compact
sizes, Light and Dark Themes, empty and populated collections, and Write,
Preview, and Split. Include long titles, multiple Tags, Search matches, and
dialogs when those areas change.

Headless shell tests protect behavior the test platform can see. They do not
prove rendered typography, focus, wrapping, or spacing. A packaging claim
needs the artifact from `mise run package`.

See [CONTRIBUTING.md](CONTRIBUTING.md#verify-a-change) for commands and
[the brand toolkit](docs/brand-toolkit.md) for screenshot and external copy rules.
The [Recently Deleted verification record](docs/recently-deleted-verification.md)
records an earlier GTK run. Use a current capture to assess the drawer.
