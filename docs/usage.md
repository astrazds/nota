# Use Nota

Nota keeps personal Markdown Notes in one local Flat Collection. Search and
Tags help you find Notes without folders or notebooks.

Nota is one app for Windows, Linux, and macOS. The controls are the same on
each. Shortcuts use `Ctrl` on Windows and Linux and `Cmd` on macOS.

## Write and find Notes

Select **New note** in the top bar or press `Ctrl+N`. Nota selects the new
Note, switches to Write, and puts the caret in the Note Title. Edit the title
and the Markdown body directly.

The formatting buttons sit between the Note Metadata and the body. **Bold**,
**Italic**, **Link**, **Strikethrough**, and **Insert table** wrap the
selected text or insert Markdown at the caret. **Heading** starts the line
that holds the caret. **Bullet list** and **Task list** start every selected
line. Each marker goes after the line's indentation. **Heading** sets any
heading level to level 2 and leaves a list item unchanged. **Bullet list**
turns a task into a bullet, and **Task list** turns a bullet into a task. A
line that already has that kind of item stays unchanged. **Bullet list** and
**Task list** leave a heading unchanged. No line format changes a thematic
break, such as `---` or `* * *`. One formatting action is one undo step.

Use **Write**, **Preview**, and **Split** in the footer.

- Write edits plain Markdown in the reading font.
- Preview renders the Markdown body and hides the formatting buttons. The
  title stays editable.
- Split shows a monospace Markdown editor beside Preview. In a window 560
  pixels wide or less, the editor sits above Preview.

A notebook that already has Notes opens in Preview. A new Note opens in Write.

Open **Notes** to find another Note. The drawer overlays the editor and does
not move the reading column. Selecting a Note closes the drawer. Escape or a
click outside the drawer also closes it.

Press `Ctrl+F` to open **Notes** with the caret in Search. Combine ordinary
words with quoted phrases, `title:`, `tag:`, or `is:pinned`. To open a result
with the keyboard, press Tab until the Note row has focus, then press Enter.

- Click a Tag below the Note Title to filter the Note List by that Tag.
  **Clear … filter** in the drawer removes it.
- **Pinned** shows pinned Notes that match the current Search.
- **All notes** shows every match again.

A filter can hide the selected Note while it stays open in the editor.

Choose **Edit tags** below the Note Title to change Tags. Type the Tags
separated by commas, then choose **Done** or press Enter. While you type, Nota
offers a matching existing Tag as a button. When the collection has Tags that
Nota can normalize, a **Clean up Tags?** prompt appears in the **Notes**
drawer. Read the proposed changes before you choose **Apply cleanup**.

The pin button beside the date pins or unpins the Note. The date is the day
that Note last changed, on your local calendar. The trash button moves
the Note to Recently Deleted. Each row in the Note List has the same two
buttons, so you can pin or move a Note without opening it. Tab reaches them
after the row.

Open **Settings** in the top bar for Theme and the Markdown syntax that
Preview renders. Theme is **Light**, **Dark**, or **System**. System follows
the operating system.

## Save and recover a deleted Note

Nota saves edits automatically after a short idle period. It also saves when
the window closes. The right end of the footer shows the Save Status. A
failed save at close keeps the window open so you can try again.

Choose the trash button below the Note Title or on its row in **Notes**. The
confirmation names the Note. Choose **Move** to move it to Recently Deleted,
or **Cancel** to keep it. Moving another Note keeps the open Note, Search, and
filters as they were.

Open **Notes**, then choose **Recently deleted** below the Note List. The
button shows the deleted count. Scroll the drawer if the section is below the
visible list.

- **Restore** returns a deleted Note to the active collection.
- **Delete** asks for confirmation, then permanently removes that Note.
- **Clear All** asks for confirmation, then permanently removes every deleted
  Note. It appears only when the section has Notes.

To keep a copy before you remove Notes permanently, choose **Save backup**.
That file includes Recently Deleted.

## Save a backup

1. Open **Notes**, then **Backup** in the drawer footer.
2. Choose **Save backup**.
3. Save the JSON file. The suggested name is `nota-backup-YYYY-MM-DD.json`.
4. Keep that file outside the application data directory if you want a
   separate recovery copy.

**Save backup** writes one complete notebook. The file contains active Notes,
Recently Deleted, Theme, and a new Backup Health time. It does not contain the
window size or edit history.

After the file is written, Nota stores that same Backup Health time locally.
The drawer footer and the Backup panel show it. The indicator does not check
that the file still exists.

## Restore from a backup

1. Open **Notes**, then **Backup**.
2. Choose **Restore from backup**.
3. Select the JSON file and read the confirmation.
4. Choose the named action to apply the file, or **Cancel** to leave the
   notebook unchanged.

Nota chooses the confirmation from the file.

- A notes-only Backup always combines Notes. New identities are added.
  Matching identities are replaced. A matching Note in Recently Deleted
  returns to the active collection. Other Notes stay. Theme and Backup Health
  stay as they are. The confirmation warns when a Note it replaces was
  modified here after the copy in the file.
- A complete notebook replaces the notebook only when the active collection
  and Recently Deleted are both empty, and Storage Recovery is not open. The
  restore applies the file's active Notes, Recently Deleted, Theme, and Backup
  Health. If the file has no Backup Health, the restore clears the local
  Backup Health.
- A complete notebook opened into a notebook that already has Notes, or
  opened during Storage Recovery, combines only the active Notes from the
  file. Recently Deleted, Theme, and Backup Health in that file are not
  applied.

When a merge replaces the open Note, the editor shows the imported text.

An older `noter.flat_collection` file and an older `noter.desktop_transition`
file follow the same choices. Keep the original file until you have checked
the notebook and reopened Nota.

To try a restore without changing your notebook, start Nota on a separate
empty profile:

```sh
nota --data-dir path/to/an/empty/folder
```

## Restore a browser-era collection

Use a complete notebook JSON exported by a legacy browser build, or a
notes-only Backup, with **Restore from backup**. Follow
[Restore from a backup](#restore-from-a-backup). Nota cannot read a browser
profile's LocalStorage directly.

## Recover unreadable saved data

When Nota reads its saved collection but cannot parse or validate it, it opens
Storage Recovery. If the operating system refuses to read the file, Nota does
not start and reports the error instead. The panel shows the reason and blocks editing until one action succeeds. It has no
close button, and Escape does nothing.

- **Restore Previous Snapshot** restores the last valid active and Recently
  Deleted pair. It is disabled when no valid snapshot exists.
- **Restore from backup** opens the same flow as the Backup panel. A complete
  notebook restored here combines its active Notes. It does not replace the
  notebook.
- **Start Empty** starts an empty collection.

Each action first copies the unreadable collection to a quarantine file in the
same directory. A Previous Snapshot is one recovery copy, not a full edit
history.

## Storage and Preview

Nota stores its data in one directory:

| System | Directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\net.astrazds.Nota` |
| Linux | `$XDG_DATA_HOME/net.astrazds.Nota`, or `~/.local/share/net.astrazds.Nota` when `XDG_DATA_HOME` is unset |
| macOS | `~/Library/Application Support/net.astrazds.Nota` |

`--data-dir` with a path selects a different directory. A relative path
starts from the current working directory. **About Nota** in the **Notes** drawer
footer shows the directory in use. When Nota cannot open, for example because
it is already open with the same notebook, a window says why.

Nota moves a predecessor `net.astrazds.Noter` or `noter` directory to the
current name only when the current directory is absent. A failed move is
reported, and Nota does not start on the predecessor directory.

Each open window holds an exclusive `profile.lock`. A second Nota cannot open
the same directory, and it exits with a message. Close Nota before you copy or
edit its files.

Nota does not encrypt its collection or Backup files. Preview shows raw HTML
as text and does not load remote images. A web or email link opens the system
handler only when you click it. The handler's network and privacy behavior is
separate. See [the privacy policy](../PRIVACY.md) for details.
