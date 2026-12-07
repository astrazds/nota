# Nota design system

Nota uses a compact Note List, a clear Writing Surface, warm functional
accents, and paper-neutral panels. One shell built on GPUI draws the same
interface on Windows, Linux, and macOS. Preview is a read-only view of the
same Note, drawn by the same toolkit as the editor.

## Sources of truth

Keep design intent here and exact values in their owners:

| Concern | Owner |
| --- | --- |
| Light and Dark palettes, font families, and control icons | [theme.rs](crates/nota-gui/src/theme.rs) |
| Width decisions: stacking, insets, title and body sizes | [layout.rs](crates/nota-core/src/layout.rs) |
| Window composition, top bar, focus, and shortcuts | [shell.rs](crates/nota-gui/src/shell.rs) |
| Notes drawer and Recently Deleted | [drawer.rs](crates/nota-gui/src/shell/drawer.rs) |
| Title, metadata, formatting buttons, panes, reading measure, and footer | [editor.rs](crates/nota-gui/src/shell/editor.rs) |
| Confirmations, panels, Storage Recovery, and notifications | [dialog.rs](crates/nota-gui/src/shell/dialog.rs) |
| Confirmation and list wording | [product.rs](crates/nota-core/src/product.rs) and the `Frame` from `nota-app` |
| Bundled fonts and icons | [assets/fonts](assets/fonts) and [assets/icons/ui](assets/icons/ui) |

Change the owner and inspect the rendered result. Do not copy token tables
into this guide.

## Color

Use Warm Capture Yellow for the primary action. **New note** is the one
primary button. Use the softer signal color for focus rings, and the selected
color for selection, hover, and the active View Mode control.

Light Theme uses warm paper surfaces. Dark Theme has its own palette and is
not an inversion. Preserve visible borders and readable text in each theme.

The `LIGHT` and `DARK` palettes in `theme.rs` define every role. `theme::apply`
writes them into the toolkit theme. Use an existing role before you add a
color.

Reserve red for destructive actions and errors, and green for success
feedback. A selected Note must also have a cue that is not color alone. The
selected row in the Note List carries a bar on its left edge.

## Typography and reading measure

Use bundled Gelasio for the Note Title, the Write body, and Preview prose and
headings. Use Source Sans 3 for controls. Split uses Source Code Pro for the
Markdown editor, and Preview code uses the same family. Write stays a plain
Markdown editor even though it uses a reading font.

`theme.rs` embeds the TrueType files in the binary and registers them at
startup. Nota loads no font from the system or the network for these roles.
Preserve the upstream font licenses in every package. See the
[font sources](assets/fonts/SOURCES.md) for the files and origins.

Center the reading column and keep its text left-aligned. `READING_MEASURE` in
`editor.rs` caps the title, metadata, formatting buttons, and the Write and
Preview body at 600 logical pixels. Split expands the body area across the
window. The title, metadata, and formatting buttons keep their centered
column.

`LayoutFrame` sets the title and body sizes and the insets for each width.
Preview text is 18 pixels alone, and 15 or 14 pixels in Split, with a 1.9
line height.

Use size and weight to establish hierarchy. Keep utility labels secondary to
the Note. Draw routine status text, such as the word count, the Save Status,
Backup Health, the Note date, and the About Nota values, with
`theme::status_label`: the font and size of a button label in the muted color.
A failed save keeps the ink color. Avoid decorative letter spacing and a monospace product identity.

## Layout and controls

The top bar holds **Notes**, **New note**, and **Settings**. **Notes** opens an
overlay drawer that does not shift the reading column. The drawer is 320 pixels
wide and covers the full width in a compact window. The editor is unavailable
until the drawer closes. Selecting a Note closes it.

Where the desktop draws no window frame, Nota draws a title bar with
minimize, maximize, and close. GNOME on Wayland is one such desktop. The main
window's close button saves before it closes. The window that explains a
failed open uses the same bar. A desktop that draws its own frame keeps that
frame, and Nota does not draw a second bar.

Keep the View Mode controls in one footer. Split uses one footer across both
panes. The footer shows the word count on the left, **Write**, **Preview**,
and **Split** in the middle, and the Save Status on the right. Split divides
the body area equally in a wide window and stacks the editor above Preview at
560 logical pixels or less.

Controls are quiet. Buttons have no border until they are hovered, selected,
or focused. Icon-only buttons carry a tooltip and an accessible name:
**Settings**, the eight formatting buttons, the trash button, and the pin
button. Actions in a panel or confirmation keep a visible outline.

The formatting buttons sit between the Note Metadata and the Markdown body.
They appear only when the Writing Surface is visible. A formatting action
keeps the selection, the caret, and the undo history.

Tags draw as links below the Note Title. Selecting a Tag opens **Notes** with
that filter. The drawer shows **All notes**, **Pinned**, and a
**Clear … filter** button for the active Tag. **Edit tags** turns the Tags
into one comma-separated field with a suggestion button and **Done**.

A Global Notification gives short-lived save, Backup, restore, and error
feedback at the top right, without permanent header chrome. It leaves after
three seconds or on **Dismiss**.

Storage Recovery is an explicit app state with named actions. It draws as a
panel over the blocked window and has no dismiss.

### Recently Deleted

Keep Recently Deleted below the active Note List, separated by a top border.
Its button shows the deleted count and expands the recovery rows. The section
starts collapsed.

Place **Restore** and **Delete** beside each deleted Note, and **Clear All**
below the rows. **Restore** is neutral. **Delete** and **Clear All** use the
theme's red. Preserve these distinctions in both themes.

The button stays visible when Recently Deleted is empty. **Clear All** appears
only when the section has Notes. The section is part of the drawer's scroll
content and is not a separate destination.

## Panels and accessibility

**Backup**, **Settings**, **About Nota**, confirmations, and Storage Recovery
share one panel frame: a paper surface, a border, a semibold title, a readable
body, and a compact action row. The frame is 420 pixels wide and never wider
than the window.

A panel covers the window, keeps Tab inside itself, and closes on Escape.
Closing returns focus to the control that opened it. A destructive
confirmation starts with focus on **Cancel**. The other panels start on
**Close**. Storage Recovery starts on the safest available action and ignores
Escape.

Give every control an accessible name. A Global Notification is a live
region, so assistive technology announces it. Use visible focus rings. Test
with the keyboard and the pointer in both themes. Keep Note Actions
discoverable without hover.

Known gaps:

- A selected button does not report its selected state to assistive
  technology.
- A panel does not report a dialog role.
- Nobody has tested the interface with Narrator, Orca, or VoiceOver.

## Visual verification

Inspect the running app after you change layout or styling. Check wide and
compact sizes, Light and Dark Themes, empty and populated collections, and
Write, Preview, and Split. Include long titles, several Tags, Search matches,
and panels when those areas change.

The headless shell tests check structure, focus, and the theme colors. They do
not load fonts or draw pixels, so they do not prove rendered typography,
wrapping, or spacing. Use the packaged app for packaging claims, and a run on
each operating system for claims about that system.

See [CONTRIBUTING.md](CONTRIBUTING.md#verify-a-change) for commands and
[the brand toolkit](docs/brand-toolkit.md) for screenshot and external copy
rules.
