# Run Nota on Windows

Nota on Windows is the same GPUI app as on Linux and macOS. The Windows
package is an unsigned x64 ZIP. It has no installer and no updater. The
executable embeds the Nota icon.

## Run the packaged app

Download the `Nota-Windows` artifact from a successful
[CI run](https://github.com/astrazds/nota/actions/workflows/ci.yml), or build
it with `mise run package`. The artifact contains `Nota-windows-x64.zip`.
Extract the ZIP to a writable folder and run `Nota.exe`. Keep the extracted
files together. The folder holds `Nota.exe` and a `licenses` directory.

This package is a development build. It is not a signed release.

## Build from source

Install [mise](https://mise.jdx.dev/). From PowerShell in the repository root:

```powershell
mise install
mise run setup:rust
mise run dev
```

`mise run verify` runs the same formatting, Cargo, Clippy, and test list as
on Linux and macOS.

`mise run package` writes `dist\Nota-windows-x64\` and
`dist\Nota-windows-x64.zip`.

## Keep verification separate from personal notes

By default, Nota stores its collection under
`%LOCALAPPDATA%\net.astrazds.Nota`. To test with an isolated collection, pass
an absolute directory:

```powershell
.\dist\Nota-windows-x64\Nota.exe --data-dir C:\Temp\nota-verification
```

A debug build is `target\debug\nota.exe` with the same flag.

Use synthetic notes. Check title and body editing, formatting and undo,
Search, Tags, pinning, Recently Deleted, Backup, and Write, Preview, and
Split. Close the app normally and reopen the same profile to prove saving.
A nonempty notebook opens in Preview. A new Note opens in Write.
Open and close the Notes drawer, then confirm that focus returns.
At 560 logical pixels or below, the drawer fills the width and Split stacks.
Use Settings for Theme and Markdown syntax.

Only one session can write a profile at a time. If Nota reports that the
profile is already open, close that window or use a different `--data-dir`.
Do not delete `profile.lock` to bypass the running session.

To verify Storage Recovery, close the isolated app first. Preserve its
`collection.json`, then replace that test file with malformed JSON. Reopen
Nota. Editing stays blocked until you choose **Restore Previous Snapshot**,
**Restore from backup**, or **Start Empty**. Starting empty preserves the
corrupt bytes in a quarantine file.

## Move Notes between computers

Open **Notes**, then **Backup**. Choose **Save backup** on the source machine
and **Restore from backup** on the destination. Read the confirmation before
you apply the file. Older notes-only Backup files and legacy `noter.*`
identifiers still import.

Nota does not synchronize machines. **Save backup** writes one complete
notebook with active Notes, Recently Deleted, Theme, and a new Backup Health
time. **Restore from backup** replaces the notebook only when the destination
is empty. Otherwise it combines the file's active Notes. See
[Import or restore a notebook](usage.md#import-or-restore-a-notebook).
