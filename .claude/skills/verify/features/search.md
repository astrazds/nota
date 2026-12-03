# Search and organise Notes

Find Notes by title, body, Tags, or pin state without changing their content.

## Sub-features

- `search-entry` opens **Notes** with the caret in Search, including `Ctrl+F`.
- `search-query` covers plain words, quoted phrases, `title:`, `tag:`, and `is:pinned`.
- `search-empty-clear` shows the empty message and restores the list on clear.
- `tags-edit-filter` edits Tags with **Edit tags** and filters through a Tag link.
- `pin` pins and unpins with the pin button.
- `tags-cleanup` shows and applies the **Clean up Tags?** prompt.

## Headless tests

- `a_keyboard_user_opens_a_filtered_search_result`
- `search_narrows_the_note_list_and_a_new_note_clears_it`
- `pinned_and_tag_filters_narrow_the_list_and_clear_again`
- `tags_are_edited_with_a_suggestion_and_the_note_can_be_pinned`
- `the_notes_drawer_takes_focus_blocks_the_editor_and_gives_focus_back`

## Live run

Create `verify` with body `save proof` and `second` with body `other`, as in
[Writing](writing.md).

- **Entry.** Choose **Notes** and require the caret in **Search notes**. Close
  the drawer with Escape. Press `Ctrl+F` and require the same state.
- **Query.** Type `proof`. Require only `verify`. Repeat with `title:verify`
  and `"save proof"`.
- **Keyboard selection.** Search for the other Note. Tab to its row and check
  its focus ring. Press Enter and require the drawer to close on that Note.
- **Empty and clear.** Type `volcano`. Require `No notes match search: volcano`
  and `Try a different search term.` Clear the field and require both Notes.
- **Tags.** Select `verify`. Choose **Edit tags**, type `work`, and choose
  **Done**. Require a `work` link below the title. Click it. Require the
  drawer to open with one row and a **Clear work filter** button. Choose that
  button and require both Notes.
- **Suggestion.** In `second`, choose **Edit tags** and type `wo`. Require a
  button that offers `work`, and choose it.
- **Pin.** Choose the pin button on `verify`. Open **Notes**, choose
  **Pinned**, and require only `verify`. Choose **All notes**. Unpin and
  require the **Pinned** list to be empty.
- **Cleanup.** Give two Notes Tags that differ only in case. Require the
  **Clean up Tags?** prompt in the drawer with the proposed change. Choose
  **Apply cleanup** only on the disposable profile.
- **Proof.** Capture the query and the rows together. Tag and pin changes must
  change only their own metadata and survive a restart.

## Gotchas

- A selected Note can stay open while its row is filtered out. Read results in
  the drawer, not in the editor.
- The editor is blocked while **Notes** is open. Close the drawer before you
  use **Edit tags** or the pin button.
- The Note List shows a match snippet as plain text. It does not highlight the
  match.
- Clear Search and the filters before an unrelated recipe.
