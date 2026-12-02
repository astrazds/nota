# Capture and save Notes

Create a Note, write its title and Markdown body, and find the same content
after Nota restarts.

## Sub-features

- `capture-button` creates and selects a Note with **New note** in the top bar.
- `capture-keyboard` creates a Note with `Ctrl+N`.
- `write-save` saves edits automatically and keeps the identity across a restart.
- `write-format` applies a formatting button as one undo step.

## Headless tests

- `a_typed_note_is_in_the_collection_file_when_the_window_may_close`
- `a_failed_flush_keeps_the_window_open_until_a_retry_succeeds`
- `quick_capture_opens_write_and_the_footer_switches_view_modes`
- `quick_capture_puts_the_caret_in_the_note_title`
- `formatting_wraps_the_selection_as_one_undo_step_and_keeps_the_caret_in_the_editor`
- `formatting_tools_show_only_while_the_writing_surface_does`

## Live run

Start on an empty profile.

- **Top bar.** Choose **New note**. Require Write, the title placeholder
  `Untitled`, and the caret in the title. Type `verify`. Click the body and
  type `save proof`. Require the footer to read `saved` after a pause.
- **Keyboard.** Press `Ctrl+N` and type `second`. Require the caret in the
  title without a click. Open **Notes** and require two rows. Select `verify`
  and require its body unchanged.
- **Formatting.** In a third Note, type `word` in the body and select it.
  Choose **Bold** and require `**word**`. Press `Ctrl+Z` once and require
  `word`. Redo, then type one character and check where it lands. Check the
  other seven buttons.
- **Persistence.** Follow the persistence steps in the main skill. After the
  restart, require title `verify`, body `save proof`, and the same UUID in
  `collection.json`.

## Gotchas

- **New note** creates and selects a Note at once. There is no draft, Cancel,
  or Save button.
- Saving waits for a short idle period. Read `saved` in the footer and the
  file before you claim persistence.
- A notebook with Notes opens in Preview, where the formatting buttons are
  hidden. Switch to **Write** or **Split** first.
- Text beyond ASCII needs an input path that sends those characters. Do not
  claim input-method behavior from an ASCII check.
