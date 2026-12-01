# Use Nota

Nota keeps personal Markdown Notes in one local Flat Collection. Search and
Tags help you find Notes without folders or notebooks.

The same window runs on Linux, Windows, and macOS. It uses the same Note
identities, Markdown rules, and saved collection formats.

## Write and find Notes

Select **New note** in the top bar or press `Ctrl+N`. On macOS the modifier
is Command. Nota selects the new Note and focuses its title. The title
placeholder is **Untitled**. Edit the title and Markdown body directly.
Formatting buttons wrap the selected text or insert Markdown at the caret.
They appear between the title and the body while Write or Split is showing.

Use **Write**, **Preview**, and **Split** in the editor footer. Write edits
plain Markdown in a reading font. Preview renders the Markdown body and hides
the formatting tools. The title remains editable. Split shows a monospace
Markdown editor alongside Preview in wide windows and stacks them at 560
logical pixels or below.

Open **Notes** to find another Note. The list overlays the editor without
moving its reading column. Selecting a Note closes the list.

Press `Ctrl+F` to open Notes and focus Search. Combine ordinary words with
quoted phrases, `title:`, `tag:`, or `is:pinned`. Click a Tag below the Note
Title to filter the Note List and open Notes. **Pinned** limits the list to
pinned Notes and keeps the current Search and Tag filter. **All notes**
removes that pin limit. The drawer shows a button whose label is Clear,
the Tag, and the word filter. That button removes the Tag filter. A filter can hide the selected Note while it remains open in the editor.

Choose **Edit tags** to change Tags. Type them separated by commas, accept a
suggestion when one is offered, and choose **Done**. When the collection has
Tags that can be normalized, the Notes drawer shows **Clean up Tags?**.
Review the proposed changes, then choose **Apply cleanup**.

Use the pin button to pin or unpin a Note. Use the delete button, labeled
**Move to recently deleted**, to start deletion. Open **Settings** for Theme
and Markdown syntax. Theme choices are **Light**, **Dark**, and **System**.

## Save and recover a deleted Note

Nota saves edits after a short idle period and flushes pending edits when
the window closes. The footer shows `saved`, `saving`, or `failed`. If it
shows `failed`, keep the window open and retry. A failed close keeps the
window open so you can retry.

Choose **Move to recently deleted** and confirm with **Move**. The
confirmation names the Note. Choose **Cancel** to keep the Note active.
Cancel starts with focus.

Open **Notes**, then expand **Recently deleted** below the active Note List.
Its header shows the deleted count. Scroll the drawer if the section is
below the visible list.

Choose **Restore** beside a deleted Note to return it to the active
collection. The adjacent **Delete** asks for confirmation before it
permanently removes that Note. Choose **Cancel** to leave the Note in
Recently Deleted. Below the deleted rows, **Clear All** asks for confirmation
before permanently clearing every deleted Note. Cancel leaves them in place.
The clear action is hidden when the section is empty.

To preserve Notes before permanently removing them, choose **Save backup**.
That file includes active Notes and Recently Deleted.

## Export a notebook

1. Open **Notes**, then **Backup** in the drawer footer.
2. Choose **Save backup**.
3. Save the JSON file. The suggested name is `nota-backup-YYYY-MM-DD.json`.
4. Keep that file outside the live application data directory if you want a separate recovery copy.

**Save backup** writes one complete notebook. The file contains active Notes,
Recently Deleted, Theme, and a new Backup Health time. It does not contain
the profile lock. After the file is written, Nota stores that same Backup
Health time locally. The indicator does not check that the file still exists.

## Import or restore a notebook

1. Open **Notes**, then **Backup**.
2. Choose **Restore from backup**.
3. Select the JSON file and read the confirmation.
4. Choose the named action to apply the file, or choose **Cancel** to leave the notebook unchanged.

Nota chooses the confirmation from the file.

- A notes-only Backup always combines notes. The confirmation title is **Import these notes?**. New identities are added. Matching identities are replaced. A matching Note in Recently Deleted returns to the active collection. Other Notes stay. Theme and Backup Health stay as they are.
- A complete notebook replaces the notebook only when the active collection and Recently Deleted are both empty, and Storage Recovery is not open. The confirmation title is **Restore this backup?**. Restore applies the file's active Notes, Recently Deleted, Theme, and Backup Health. If the file has no Backup Health, restore clears the local Backup Health.
- A complete notebook opened into a notebook that already has Notes, or opened during Storage Recovery, combines only the active Notes from the file. Recently Deleted, Theme, and Backup Health in that file are not applied.

An older `noter.flat_collection` file and an older `noter.desktop_transition`
file follow the same choices. Keep the original export until you have checked
the notebook and reopened Nota.

To restore into an empty notebook without changing the current one, launch
Nota with an absolute `--data-dir` that points at a new directory. See
[Contributing](../CONTRIBUTING.md#use-an-isolated-profile).

## Restore a browser-era collection

Use a complete notebook JSON exported by a legacy browser build, or import a
notes-only Backup with **Restore from backup**. Follow
[Import or restore a notebook](#import-or-restore-a-notebook).
Nota cannot read a browser profile's LocalStorage directly.

## Recover unreadable saved data

When Nota cannot parse its current collection, it shows Storage Recovery and
keeps normal editing disabled. The panel offers these actions.

- **Restore Previous Snapshot** restores the last valid active and Recently Deleted pair, when a valid snapshot exists. The button is disabled when no snapshot exists.
- **Start Empty** preserves the corrupt payload in a quarantine file and starts an empty collection.
- **Restore from backup** opens the same import flow. A complete notebook imported here combines its active Notes. It does not replace the notebook.

The panel stays up until one action succeeds. A Previous Snapshot is one
recovery copy, not a full edit history.

## Storage and Preview

Linux data lives under `$XDG_DATA_HOME/net.astrazds.Nota`, or
`~/.local/share/net.astrazds.Nota` when `XDG_DATA_HOME` is unset. Windows uses
`%LOCALAPPDATA%\net.astrazds.Nota`. macOS uses
`~/Library/Application Support/net.astrazds.Nota`.
An absolute `--data-dir` selects that directory as the profile on every
platform. Discovery, used when you omit `--data-dir`, migrates a predecessor
`net.astrazds.Noter` or `noter` directory only when the canonical directory
is absent. A failed migration is reported instead of silently using the
predecessor directory.

Each open session holds an exclusive `profile.lock`. A second writer cannot
open the same profile. It exits with an error. It does not bring an existing
window forward. Close Nota before copying or editing its profile files.

Nota does not encrypt its collection or Backup files. Preview shows raw HTML
as text and does not fetch remote images. Activating an allowed web or email
link opens the system handler, whose network and privacy behavior is separate.
See [the privacy policy](../PRIVACY.md) for details.

A short notification appears at the top right for save, Backup, import, and
error feedback. It leaves after three seconds, or when you choose **Dismiss**.
The editor footer keeps its own save word.
