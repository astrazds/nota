# Write, Preview, and Split

Read the selected Markdown Note in Preview or beside its Writing Surface.

## Sub-features

- `mode-write` keeps the editable title and body available.
- `mode-preview` renders the body under the shared title and metadata.
- `mode-split` shows the editor and Preview side by side, or stacked in a compact window.
- `preview-policy` shows raw HTML as text and opens only allowed links.
- `markdown-help` shows the syntax reference in **Settings**.
- `drawer-overlay` opens **Notes** over the editor without moving the column.

## Headless tests

- `a_nonempty_profile_opens_in_preview_without_repeating_the_title`
- `split_puts_preview_beside_the_editor_and_below_it_in_a_compact_window`
- `preview_shows_raw_html_as_text_and_opens_only_allowed_links`
- `settings_lists_the_markdown_syntax_and_closes_on_escape`
- `the_window_uses_notas_paper_palette_and_font_families`

## Live run

Select a synthetic Note with a heading, a list, a table, a link, and a code
block.

- **Write.** Choose **Write** in the footer. Require the editable title and
  body and the formatting buttons.
- **Preview.** Choose **Preview**. Require the rendered body, no formatting
  buttons, and the title still editable. Require no second copy of the title
  when the body starts with a matching `#` heading.
- **Split.** In a wide window, choose **Split**. Require two equal panes and
  one footer. Type in the editor and require Preview to follow.
- **Compact.** Narrow the window to 560 pixels or less. Require the editor
  above Preview. Open **Notes** and require the drawer to fill the width.
- **Settings.** Choose **Settings**. Require **Theme** and **Markdown syntax**.
  Press Escape and require focus back on the **Settings** button.
- **Themes.** Repeat Preview and Split in Light and Dark.
- **Proof.** Save a screenshot of each mode and size. Inspect the title
  position, the line measure, the footer, clipping, and focus.

## Gotchas

- Opening the drawer must not move the reading column. Closing it returns
  focus to the control that had it.
- A link click opens the system browser or mail app. Avoid it in a local
  fixture, or use a harmless address.
- Preview headings use Gelasio. That is recorded in ADR-0013 and is not a
  defect.
