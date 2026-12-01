# Backup and storage recovery

Export the notebook, confirm a merge, and recover a collection through explicit choices.

## Checks

- **Notes**, then **Backup**, then **Save backup** writes a complete notebook and updates Backup Health. The suggested name is `nota-backup-YYYY-MM-DD.json`. The file kind is `nota.desktop_transition`.
- **Restore from backup** on a notebook that already has Notes offers **Import these notes?** for a complete file. Cancel leaves the collection unchanged. Confirming replaces matching Notes and keeps unrelated Notes.
- In an empty profile, restoring `crates/nota-core/tests/fixtures/desktop-transition-v1.json` offers **Restore this backup?**. After a restart, importing that file again offers **Import these notes?**.
- After an orderly shutdown, replace that profile's `collection.json` with invalid JSON and reopen it. The recovery panel blocks editing. **Restore Previous Snapshot** is enabled only when a snapshot exists. **Start Empty** writes a quarantine file. **Restore from backup** during recovery merges a complete file instead of replacing the notebook.

Use a separate disposable profile for each recovery action.
