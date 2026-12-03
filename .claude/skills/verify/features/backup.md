# Backup and Storage Recovery

Save the notebook to a file, restore from a file, and recover a collection
that cannot be read.

## Sub-features

- `backup-save` writes a complete notebook and updates Backup Health.
- `backup-restore` confirms from the session text, then merges or restores.
- `storage-recovery` offers **Restore Previous Snapshot**, **Restore from backup**, and **Start Empty**.

## Headless tests

- `save_backup_writes_the_whole_notebook_where_the_user_chooses`
- `a_backup_merge_that_replaces_the_open_note_reloads_the_editor`
- `restore_from_backup_previews_the_file_and_restores_an_empty_notebook`
- `storage_recovery_blocks_the_window_until_the_previous_snapshot_is_restored`
- `storage_recovery_without_a_snapshot_starts_empty_and_keeps_the_corrupt_bytes`
- `a_backup_can_be_restored_from_storage_recovery`

The tests answer the file dialogs through the test platform. Only a live run
opens a real file dialog.

## Live run

Create synthetic Notes with [Writing](writing.md). Keep saved files in the
evidence directory. Use a new profile for each recovery case.

- **Save.** Open **Notes**, then **Backup**, then **Save backup**. Save
  `backup.json` in the evidence directory. Require the notification
  **Backup exported** and Backup Health **Up to date**. Read the file. Require
  `kind` `nota.desktop_transition`, the new health time, each active Note,
  and `recently_deleted_notes`.
- **Merge.** Edit a saved Note and create an unrelated Note. Choose
  **Restore from backup** and select the file. Require **Import these notes?**
  with the add and replace counts and a warning about the newer local edit.
  Cancel once and compare. Repeat and
  confirm. Require the saved Note back, the unrelated Note kept, and Theme
  unchanged. Edit only the imported title, close, and reopen. Require the
  imported body to survive.
- **Exact restore.** On an empty profile, restore
  `crates/nota-core/tests/fixtures/desktop-transition-v1.json`. Require
  **Restore this backup?** Confirm, and compare active and deleted Notes with
  the fixture. Restore the same file again and require **Import these notes?**
- **Corrupt start.** After an orderly close of a disposable run, keep its
  `collection.json` and `collection.previous.json` as evidence. Then replace
  `collection.json` with invalid JSON. Restart. Require the panel
  **Nota could not read the saved collection**, no close button, and no effect
  from Escape. Try each action on its own profile with the same fault. Require
  the previous collection, an empty collection, or the previewed restore, and
  a `collection.corrupt-*.json` quarantine file each time.
- **Proof.** Keep the file dialog captures, the confirmations, the saved JSON,
  and the collection copies. A cancelled or rejected action must leave the
  collection unchanged.

## Gotchas

- A complete file replaces the notebook only when both collections are empty
  and Storage Recovery is closed. Every other case merges its active Notes.
- **Restore Previous Snapshot** is disabled when no valid snapshot exists.
- Invalid JSON is allowed only as a fault fixture on a disposable profile. It
  is never a shortcut for a real edit.
