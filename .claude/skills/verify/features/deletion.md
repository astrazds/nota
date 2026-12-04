# Recently Deleted

Move a named Note to Recently Deleted, restore it, or remove it for good.

## Sub-features

- `delete-confirm` names the Note and can be cancelled.
- `row-actions` pins, unpins, and moves a Note from its Note List row without
  changing the open Note, Search, or the drawer.
- `delete-recoverable` moves the Note into Recently Deleted.
- `restore-note` returns the same Note to the collection.
- `delete-permanent` confirms, then removes one deleted Note.
- `clear-all` confirms with the count, then removes every deleted Note.
- `deleted-section-visual` keeps the recovery section distinct in both themes.

## Headless tests

- `deleting_a_note_asks_first_with_focus_on_cancel_and_blocks_the_window`
- `recently_deleted_restores_one_note_and_deletes_another_for_good`
- `clear_all_names_the_count_and_keeps_everything_on_cancel`
- `a_keyboard_user_pins_and_deletes_another_note_from_its_row`
- `deleting_the_open_note_from_its_row_opens_the_next_and_long_titles_keep_their_actions`

## Live run

Create synthetic Notes with [Writing](writing.md). Record their UUIDs.

- **Empty section.** Open **Notes**. Require **Recently deleted (0)**. Choose
  it and require no rows and no **Clear All**.
- **Confirmation.** Choose the trash button below the Note Title. Require
  **Move to Recently Deleted?** naming the Note, with focus on **Cancel**.
  Choose **Cancel** and require the collection unchanged.
- **Move.** Repeat and choose **Move**. Require the row to leave the Note List
  and the count to rise. Copy the collection and require the same UUID and
  content in `recently_deleted_notes`.
- **Row actions.** Open one Note, then open **Notes** and type a Search that
  shows another. Tab past its row to the pin button and press Enter. Require
  the row to show **Pinned** while the editor, Search, and drawer stay. Tab to
  the trash button and press Enter. Require the prompt to name that Note.
  Cancel, then repeat and choose **Move**. Require the open Note unchanged and
  the drawer still open with the same Search.
- **Appearance.** Move a second Note, one with a long title. In Light and
  Dark, expand the section. Require neutral **Restore**, red **Delete**, and
  red **Clear All** below the rows. Check a compact window.
- **Restore.** Choose **Restore** beside the first Note. Require its row and
  content back with the same UUID. Restart and confirm.
- **Permanent delete.** Choose **Delete** beside a disposable Note. Require
  **Delete this note permanently?** Cancel once and require no change. Repeat
  and confirm. Require the Note absent from both collections.
- **Clear All.** Choose **Clear All**. Require the count in the prompt. Cancel
  and require no change. Repeat and confirm on the disposable profile.

## Gotchas

- **Restore** beside a deleted Note is not **Restore from backup**. The second
  one reads a file.
- Both permanent actions ask first. Report them separately from the
  recoverable move.
- Recently Deleted starts collapsed each time the app starts.
