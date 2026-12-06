# Architecture

Nota is one Rust workspace. A toolkit-independent domain core and a shared
application layer sit under one shell built on [GPUI](https://gpui.rs/). The
same shell runs on Windows, Linux, and macOS.
[ADR-0013](adr/0013-gpui-single-frontend.md) records the decision and the
migration from the GTK and WinUI frontends. Backup v1 and desktop-transition
import remain permanent compatibility contracts.

## Dependency direction

```text
nota-gui  ->  nota-app  ->  nota-core
xtask (packaging, depends on none of them)
```

- `nota-core` owns Notes, Search, Tags, Markdown rules, layout decisions,
  and the exchange formats. It depends on no UI toolkit and does no file I/O.
- `nota-app` owns application state, persistence, recovery, and the command
  inventory. It depends on `nota-core` only.
- `nota-gui` owns the window, widgets, input, focus, file dialogs, theme, and
  fonts. It builds the `nota` binary. It reaches the rest only through
  `nota_app::session::Session`.
- `xtask` packages the release binary for the host platform.

The workspace forbids unsafe Rust.

| Change | Owner | Behavior checks |
| --- | --- | --- |
| Note mutation, selection, recoverable deletion, and restoration | `crates/nota-core/src/note_workspace.rs` and `note_collection.rs` | Core workspace tests |
| Search results, snippets, and Tags | `crates/nota-core/src/note_discovery.rs`, `note_list_interaction.rs`, `search_query.rs`, and `tag_rules.rs` | Core discovery tests |
| Backup and desktop-transition formats | `crates/nota-core/src/backup.rs`, `transition.rs`, and `exchange.rs` | Compatibility fixtures in `crates/nota-core/tests/fixtures/` |
| Markdown formatting and the Preview source | `crates/nota-core/src/markdown_editing.rs` and `markdown_preview.rs` | Core Markdown tests |
| Notebook construction | `crates/nota-core/src/identity.rs` | Core identity tests |
| Width layout | `crates/nota-core/src/layout.rs` | Core layout tests |
| Confirmation copy | `crates/nota-core/src/product.rs`, and `exchange.rs` for an import | Session tests |
| The one open confirmation (`Pending`) and what it carries | `crates/nota-app/src/session.rs` | Session tests |
| Application state transitions | `crates/nota-app/src/app.rs` | Application tests |
| Command inventory | `crates/nota-app/src/command.rs` | Session tests |
| Painted frame | `crates/nota-app/src/frame.rs` | Session tests |
| Atomic storage, save lifecycle, and Storage Recovery | `crates/nota-app/src/storage.rs`, `persistence.rs`, and `session.rs` | Storage and session tests |
| Link policy for Preview | `crates/nota-app/src/preview.rs` | Preview tests |
| Window, top bar, focus, shortcuts, and file dialogs | `crates/nota-gui/src/shell.rs` | Headless shell tests and a live run |
| Notes drawer | `crates/nota-gui/src/shell/drawer.rs` | Headless shell tests and a live run |
| Title, metadata, formatting buttons, panes, and footer | `crates/nota-gui/src/shell/editor.rs` | Headless shell tests and a live run |
| Confirmations, panels, Storage Recovery, and notifications | `crates/nota-gui/src/shell/dialog.rs` | Headless shell tests and a live run |
| Palette, fonts, and icons | `crates/nota-gui/src/theme.rs` | Headless shell tests and screenshots |
| Window size and launch arguments | `crates/nota-gui/src/lib.rs` and `main.rs` | Headless shell tests and a packaged run |
| Packages | `crates/xtask/src/main.rs` | `mise run package` in CI on three hosts |

## Follow a change through the app

`Session` in `crates/nota-app/src/session.rs` owns `AppModel`, `NativeStore`,
the profile lock, and `PersistenceWorker`. `Command` in
`crates/nota-app/src/command.rs` is the only command inventory. It is a plain
Rust enum.

The shell contract has two calls, plus `Session::format` for a Formatting Tool
edit that changes no state:

- `Session::apply(Command) -> Result<(), SessionError>` changes state.
- `Session::frame() -> Frame` returns everything the shell paints.

`Shell` in `crates/nota-gui/src/shell.rs` is the root view. `Shell::dispatch`
is the only path that changes the `Session`. After each command, `Shell::painted`
reads a new `Frame` and reconciles the widgets with it. The shell does not
choose list copy, health copy, confirmation copy, or stacking. Those arrive in
the `Frame`.

A few things are shell state and not `Session` state: which panel is open
(**Backup**, **Settings**, or **About Nota**), whether Recently Deleted is
expanded, and where focus returns when an overlay closes.

### Saving

`AppModel` delegates Note mutations to `NoteWorkspace` and increments its save
revision after a persistent change. `Session` schedules `PersistenceWorker`,
which coalesces edits and writes through `NativeStore` on a background thread.
When a save finishes, the worker wakes the shell through a channel, and the
shell sends `Command::Snapshot` to read the new Save Status.

Closing the window calls `Shell::flush_before_close`. It stores the window
size, then flushes. A failed flush keeps the window open for a retry.

### Editing

The title and tags are GPUI `InputState` entities, and the body is a
`TextareaState`. An edit event sends `Command::EditNote` with the Note UUID
and the next edit sequence. The shell loads text into an editor when the
selected Note's identity changes. It also loads when a confirmation closes
and the selected Note itself changed, which is how a Backup merge replaces
the open Note. A save response does not load the editor, so it does not
reset the caret or the undo history.

Core Markdown formatting accepts UTF-8 byte ranges, and the editor reports
its selection in UTF-8 bytes. `Shell::format` calls `Session::format`, which
returns the replaced byte range, its new text, and the new selection. The
shell applies that as one replacement. That makes one formatting action
one undo step.

### Preview

Preview has no webview. `preview_markdown` in `nota-core` returns the Markdown
source, minus a leading top-level heading that repeats the Note Title. The
shell hands that source to the GPUI Markdown view in
`crates/nota-gui/src/shell/editor.rs`.

- Raw HTML renders as text. The view's raw HTML extension is off.
- Nota installs no HTTP client, so a remote image cannot load.
- A link opens only on a click, and only when
  `external_navigation_target` in `crates/nota-app/src/preview.rs` allows its
  scheme: `http`, `https`, or `mailto`.

### Search and the Note List

Search uses `NoteListInteraction` to produce a render-ready projection.
`Session::frame` places the rows, the list copy, Backup Health, and any open
`Prompt` on the `Frame`. The drawer paints rows from the `Frame` and keys each
row by Note UUID.

### Files

**Save backup** and **Restore from backup** open the platform file dialog
through GPUI. The shell reads a chosen file off the UI thread and sends
`Command::ImportNotebook`. The `Session` then stages the file and asks for
confirmation. `Command::ExportNotebook` writes the file the user named.

## Focus layout ownership

`AppModel::new` opens a nonempty collection in Preview. Quick Capture switches
to Write, selects the new Note, closes the drawer, and asks the shell to focus
the Note Title. The **Notes** drawer starts closed at every window width.
`Frame::drawer_open` owns the drawer state.

`LayoutFrame::from_width` in `nota-core` makes every width decision. The shell
sends `Command::Resize` when the window width changes and applies the numbers
it gets back.

- Write and Preview use a centered reading column, capped at 600 logical
  pixels in `crates/nota-gui/src/shell/editor.rs`.
- Split divides the body area equally above 560 logical pixels and stacks the
  editor above Preview at 560 or below.
- At 760 or below, Split uses narrower insets and a smaller title.
- The drawer is 320 pixels wide, or the full width when the layout says so.

Overlays trap focus. The drawer and each modal are wrapped in a GPUI focus
trap, and `move_focus` in `shell.rs` returns focus to the previous control
when the overlay closes. `Shell::modal` picks the one modal that shows: a
confirmation wins over Storage Recovery, and Storage Recovery wins over a
panel.

Gelasio provides reading text, Source Sans 3 provides controls, and Source
Code Pro provides code and Split editing. `crates/nota-gui/src/theme.rs`
embeds the TrueType files from `assets/fonts/` in the binary and registers
them at startup. It also embeds the interface icons from `assets/icons/ui/`.

## Boundaries worth preserving

Keep `NoteWorkspace` and `NoteListInteraction` as the domain behavior
boundaries. `Notebook::try_new` is the only constructor for active Notes and
Recently Deleted. Keep focus and page composition in `nota-gui`. Keep save and
recovery invariants in `nota-app`.

Keep `Shell::dispatch` as the only path into the `Session`. A widget that
changes state without a `Command` cannot be tested through the `Session` and
will drift from the `Frame`.

Keep Backup v1, desktop-transition v1, legacy kind acceptance, UUID identity,
and merge-only import compatible. Keep current and previous snapshots as
complete active and Recently Deleted collection pairs. The acceptance fixtures
live in `crates/nota-core/tests/fixtures/`. A profile written by the last GTK
and WinUI release is in `crates/nota-gui/tests/fixtures/`.

## Storage and compatibility

`NativeStore` validates the active and Recently Deleted collections together.
It writes `collection.json` atomically and retains `collection.previous.json`
as the last valid pair. Preferences and Backup Health have separate files.
`preferences.json` holds Theme and the window size. Collection bytes that do
not parse or validate enter `LoadOutcome::Recovery`. A read error is a
`StorageError::Io`, and `Session::open` fails. Bad data is never silently
replaced with starter
Notes.

`Session` holds an exclusive OS file lock on `profile.lock` for its lifetime.
The lock file can remain after exit. Its presence alone does not mean that a
session is running. The OS lock controls access. A second launch on the same
profile fails with `profile_in_use`. The binary shows any error raised before
the main window opens in a small window, because the Windows release build
has no console.

`NativeStore::discover` chooses the profile directory:
`%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS, and
`XDG_DATA_HOME` or `~/.local/share` elsewhere, each with
`net.astrazds.Nota` appended. It moves a predecessor directory there when the
current one is absent. `--data-dir` bypasses discovery. The binary makes a
relative path absolute before it opens the `Session`.

`nota_core::exchange` sniffs a picked file. A flat collection always merges
through `NoteWorkspace`, including identities currently in Recently Deleted.
A complete notebook replaces the destination only when both collections are
empty and Storage Recovery is off. That replace transfers Theme and Backup
Health, including a missing health value. Any other complete file merges its
active Notes and drops the file's trash, Theme, and health. The two codecs
keep separate fixtures.

See [the user guide](usage.md) for the user-facing recovery choices.

## Verification entrypoints

`mise.toml` defines the tool versions and tasks. The tasks are the same on
every platform.

| Task | What it runs |
| --- | --- |
| `mise run verify` | Format check, Clippy with `-D warnings`, and all workspace tests |
| `mise run test:core` | The `nota-core` tests only |
| `mise run dev` | The app from source |
| `mise run package` | The release build and the package for the host |
| `mise run doc` | API documentation under `target/doc/` |

The shell tests in `crates/nota-gui/tests/shell.rs` run headless on the GPUI
test platform. They click, type, and press keys in a real `Shell` on a real
`Session` and a temporary profile. They answer file dialogs through the test
platform. They do not load fonts or draw pixels, so layout and appearance
still need a live run.

CI runs `mise run verify` and `mise run package` on Windows, Ubuntu, and
macOS, and uploads each package.

Use the [verification procedure](../.claude/skills/verify/SKILL.md) for
isolated live runs and persistence proof. Development prerequisites are in
[CONTRIBUTING.md](../CONTRIBUTING.md).
