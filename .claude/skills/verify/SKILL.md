---
name: verify
description: Verify Nota's interface after a behavior or visual change. Use for headless interface tests, an isolated live launch, keyboard and pointer workflows, persistence proof, and screenshots.
---

# Verify Nota

Nota is one GPUI app for Windows, Linux, and macOS. Verify a change in two
layers. Run the headless interface tests first. Then drive the real app for
anything the tests cannot see. Read [the feature index](features/README.md),
then the recipe for the feature you changed.

## Layer 1: headless tests

```sh
mise run verify
```

`crates/nota-gui/tests/shell.rs` opens the real `Shell` on a real `Session`
and a temporary profile. The tests click, type, press keys, and answer file
dialogs through the GPUI test platform. They prove behavior, focus, and what
is written to `collection.json`.

They do not load fonts or draw pixels. They cannot prove appearance, wrapping,
spacing, a real file dialog, an input method, or a screen reader. Add or
change a test when you change behavior, and say which test covers it.

To run one test:

```sh
mise exec -- cargo test -p nota-gui --locked --test shell <test name>
```

## Layer 2: live run

Run from the repository root. Build first, then start the binary directly so
you know its process ID.

```sh
mise exec -- cargo build -p nota-gui --locked
```

Use a new, empty, absolute directory as the profile. Never point a run at the
user's own notebook.

On Linux or macOS:

```sh
nota_profile=$(mktemp -d)
./target/debug/nota --data-dir "$nota_profile" &
nota_pid=$!
```

On Windows, in PowerShell:

```powershell
$notaProfile = Join-Path ([System.IO.Path]::GetTempPath()) ('nota-verify-' + [guid]::NewGuid())
New-Item -ItemType Directory $notaProfile | Out-Null
$nota = Start-Process .\target\debug\nota.exe -ArgumentList '--data-dir', "`"$notaProfile`"" -PassThru
```

If `CARGO_TARGET_DIR` is set, use the binary under that directory.

Ready means the window shows **Notes**, **New note**, the `Nota` wordmark, and
**Settings**. On a new profile, the **Notes** drawer shows `No notes yet.` Capture
this state before you change anything.

To start from known Notes, copy
`crates/nota-gui/tests/fixtures/profile-2.0.0-alpha.1/collection.json` into
the profile before launch. To start in a theme, write `preferences.json`:

```json
{"theme":"dark","window_width":1180,"window_height":760}
```

`theme` is `light`, `dark`, or `system`.

## Drive

On Windows, use the helper in this folder. It starts Nota on a new temporary
profile, captures only that window, and posts clicks and text to that window
only. The window does not need focus, and no input can reach another
application. Run it with Windows PowerShell from the repository root:

```powershell
$w = '.claude\skills\verify\nota-window.ps1'
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $w start
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $w shot -ProcessId <pid> -Out <png>
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $w click -ProcessId <pid> -X <x> -Y <y>
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $w type -ProcessId <pid> -Text 'verify'
powershell.exe -NoProfile -ExecutionPolicy Bypass -File $w close -ProcessId <pid>
```

- `start` prints the process ID and the profile directory. Pass `-DataDir` to
  reuse a profile, and `-Exe` for a build that is not `target\debug\nota.exe`.
- `shot` saves a DPI-aware capture. Read the PNG, and take `-X` and `-Y` for
  `click` from its pixels.
- `close` closes the window through its title bar. It prints `exited=True`
  with the exit code, or `exited=False` when the window is still open after
  eight seconds. `exited=True code=unknown` means Nota exited before the
  helper could read its code. When no process has that ID it prints `not-running pid=<pid>`.
  That line proves nothing about the close. The ID can be wrong, or Nota can
  have exited earlier.
- Every action except `start` refuses a process that is not named `nota`.

The helper posts window messages, so it cannot hold a modifier key. It cannot
drive `Ctrl+N`, `Ctrl+Z`, a drag, a real file dialog, or an input method.
Verify a shortcut with its headless test and say that the live run skipped it.

On Linux and macOS this repository ships no helper. Drive the window with
computer use, an accessibility driver, or a person at the keyboard.

With any driver:

- Take a fresh capture before each pointer action, and take coordinates from
  that capture.
- Check the window after each batch before you choose the next target.
- A panel or the drawer blocks the editor. Close it before you act on the
  editor.

With a driver that sends real key events, prefer the keyboard where the
recipe allows it. `Ctrl+N` creates a Note and `Ctrl+F` opens **Notes** on
Search. Use `Cmd` on macOS. Tab moves focus, and Escape closes the drawer or a
panel.

Follow every entry point of the feature, or report the exact skip. A passing
pointer path does not verify its shortcut.

## Evidence

Keep screenshots and file copies in one directory outside the repository, or
under an ignored path. Give each capture a distinct name. Record the commit,
the operating system, the display scaling, each action, and the observed
result.

Use real controls. Do not write the collection file to fake an edit.

For persistence:

1. Wait for the Save Status at the right end of the footer to read `saved`.
2. Copy `collection.json` from the profile.
3. Close the window with its title-bar button and require the process to exit.
4. Start the app again on the same profile.
5. Reopen the Note. Compare identities and contents with the copy, not only
   that the file exists.

For Backup, keep the saved file and compare its contents and the merge or
restore result with what the window shows. Use synthetic Notes only.

## Cleanup

Close the window through the interface and wait for the process. If a failed
attempt leaves the app running, stop only the process ID you recorded. A
forced stop does not prove the close-time save. Then remove only this run's
profile directory.

## Limits

State these in the report when they apply:

- A run on one operating system does not prove another.
- A debug build does not prove the package. For a packaging claim, run
  `mise run package` and start the packaged app on a new profile.
- Nobody has checked the app with Narrator, Orca, VoiceOver, or an input
  method. Do not report these as verified unless you ran them.

Keep the feature map current with `/maintain-verification-skill`.
