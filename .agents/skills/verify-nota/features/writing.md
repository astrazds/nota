# Capture and save Notes

Create a Note, write its title and Markdown body, and recover the same content after restarting Nota.

## Checks

- **New note** in the top bar creates and selects a Note and focuses the title. The placeholder is **Untitled**.
- `Ctrl+N` does the same. On macOS the modifier is Command.
- An existing collection opens in Preview. A new Note opens in Write.
- Formatting tools sit between the title and the body in Write and Split. One click wraps the selection. One undo removes that format.
- The footer shows `saved` after the idle save. Close the window, reopen the same `--data-dir`, and require the same title, body, and Note id in `collection.json`.

## Limits

Do not claim an input-method or Unicode caret result from an ASCII check. Say which path you did not run.
