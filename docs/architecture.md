# Architecture

Nota has a toolkit-independent Rust domain core, a shared application layer,
and one GPUI shell. The shell runs on Linux, Windows, and macOS.
[ADR-0013](adr/0013-gpui-single-frontend.md) records that choice. Backup v1
and desktop-transition import remain permanent compatibility contracts.

## Dependency direction

`nota-core` has no dependency on a UI toolkit or on disk. `nota-app` depends
on `nota-core` and owns application state, persistence, and recovery.
`nota-gui` depends on `nota-app` and owns the window. `xtask` packages the
`nota` binary. The workspace forbids unsafe Rust.

| Change | Owner | Behavior checks |
| --- | --- | --- |
| Note mutation, selection, recoverable deletion, and restoration | `crates/nota-core/src/note_workspace.rs` and `note_collection.rs` | Core workspace tests |
| Search results, snippets, and Tags | `crates/nota-core/src/note_discovery.rs`, `note_list_interaction.rs`, and `tag_rules.rs` | Core discovery tests and session tests |
| Backup and desktop-transition formats | `crates/nota-core/src/backup.rs` and `transition.rs` | Backup workflows and compatibility fixtures |
| Markdown source for Preview, and formatting | `crates/nota-core/src/markdown_preview.rs` and `markdown_editing.rs` | Core Markdown tests |
| Notebook construction | `crates/nota-core/src/identity.rs` | Core identity tests |
| Width layout | `crates/nota-core/src/layout.rs` | Core layout tests |
| Confirmation prompts | `crates/nota-core/src/product.rs` | Session workflows |
| Application state transitions | `crates/nota-app/src/app.rs` | Application tests |
| Command inventory | `crates/nota-app/src/command.rs` | Session workflows |
| Painted frame | `crates/nota-app/src/frame.rs` | Session workflows |
| Storage Recovery and save lifecycle | `crates/nota-app/src/storage.rs` and `persistence.rs` | Persistence and session tests |
| Link scheme check | `crates/nota-app/src/preview.rs` | Preview tests |
| Window, drawer, editor, and dialogs | `crates/nota-gui/src/shell.rs` and `shell/` | `crates/nota-gui/tests/shell.rs` |
| Palette, fonts, and icons | `crates/nota-gui/src/theme.rs` | Shell tests and a live window |
| Packages | `crates/xtask/src/main.rs` | `mise run package` on the host |

## Follow a change through the app

`Session` in `crates/nota-app/src/session.rs` owns `AppModel`, `NativeStore`,
the profile lock, and `PersistenceWorker`. `Command` in
`crates/nota-app/src/command.rs` is the only command inventory. The shell
calls `Session::apply` from `Shell::dispatch`. There is no second command path.

`AppModel` delegates Note mutations to `NoteWorkspace` and increments its save
revision after a persistent change. `Session` schedules `PersistenceWorker`,
which coalesces edits and writes through `NativeStore`. The worker's
completion callback becomes `Command::Snapshot`. Normal saves run off the UI
thread. The debounce is 300 milliseconds. A failed close-time flush keeps the
window open for retry.

Search uses `NoteListInteraction` to produce a render-ready projection,
including highlight ranges. The drawer paints the row title and preview as
plain text. `Session::frame` places the list copy, backup health, and any
open prompt on `Frame`.

Formatting accepts UTF-8 byte ranges. The shell reads the editor selection in
bytes, sends `Command::Format`, and replaces that selection so undo stays in
the editor. `preview_markdown` returns the Markdown Preview draws. A leading
top-level heading that repeats the Note Title is left out. Preview is a GPUI
Markdown view in `crates/nota-gui/src/shell/editor.rs`. Raw HTML is shown as
text. The process installs no HTTP client, so a remote image is not fetched.
A link click calls `external_navigation_target` and opens only `http`,
`https`, and `mailto`.

The process opens `Session` before the window. A failed open prints to
standard error and exits. A second launch of the same profile fails on
`profile.lock`.

## Focus layout ownership

`AppModel::new` opens a nonempty collection in Preview. Quick Capture switches
to Write, selects the new Note, and closes navigation. The Notes drawer starts
closed at every window width. `AppModel::note_list_visible` is that state.
Opening the drawer blocks the editor until the drawer closes. Selecting a
Note closes the drawer.

The Note Title and metadata stay above the body in Write, Preview, and Split.
Write and Preview use a centered reading measure of 600 logical pixels. Split
divides the body area equally above 560 logical pixels and stacks the editor
above Preview at 560 or below. The narrow split is the range above 560 and at
or below 760. `LayoutFrame::from_width` makes that decision. The shell applies
`writing_insets` and `preview_insets` from the same frame.

`crates/nota-gui/src/theme.rs` registers the bundled TrueType fonts and holds
the Light and Dark palettes. Gelasio is the Note Title, the Write body, and
Preview, including Preview headings. Source Sans 3 is the control font.
Source Code Pro is code and the Split editor.

## Boundaries worth preserving

Keep `NoteWorkspace` and `NoteListInteraction` as the domain behavior
boundaries. `Notebook::try_new` is the only constructor for active Notes and
Recently Deleted. Keep save and recovery invariants in `nota-app`. Keep
window composition in `nota-gui`.

Keep Backup v1, desktop-transition v1, legacy kind acceptance, UUID identity,
and merge-only import compatible. Keep current and previous native snapshots
as complete active and Recently Deleted collection pairs. The acceptance
fixtures live in `crates/nota-core/tests/fixtures/`.

## Storage and compatibility

`NativeStore` validates the active and Recently Deleted collections together.
It writes `collection.json` atomically and retains `collection.previous.json`
as the last valid pair. Preferences and Backup Health have separate files.
Unreadable collection data enters `LoadOutcome::Recovery`. It is never
silently replaced with starter Notes.

`Session` holds an exclusive OS file lock on `profile.lock` for its lifetime.
The lock file can remain after exit. Its presence alone does not mean that a
session is running. The OS lock controls access.

Discovery uses one directory name, `net.astrazds.Nota`.

| Platform | Default parent |
| --- | --- |
| Linux | `$XDG_DATA_HOME`, or `~/.local/share` when that variable is unset |
| Windows | `%LOCALAPPDATA%` |
| macOS | `~/Library/Application Support` |

When the canonical directory is absent, discovery renames a predecessor
`net.astrazds.Noter` or `noter` directory into it. An absolute `--data-dir`
uses that path as the profile and does not rename a predecessor.

`nota_core::exchange` sniffs a picked file. A flat collection always merges
through `NoteWorkspace`, including identities currently in Recently Deleted.
A complete notebook replaces the destination only when both collections are
empty and Storage Recovery is off. That replace transfers Theme and Backup
Health, including a missing health value. Any other complete file merges its
active Notes and drops the file's trash, Theme, and health. The two codecs
keep separate fixtures.

See [the user guide](usage.md) for the user-facing recovery choices.

## Verification entrypoints

`mise.toml` defines the tasks. `mise run verify` runs formatting, Cargo
checks, Clippy, and the workspace tests, on every platform. `mise run package`
builds the release binary and writes the host package under `dist/`.
`mise run doc` builds API documentation and is not part of `verify`.

CI runs `verify` and `package` on `windows-2025`, `ubuntu-26.04`, and
`macos-latest`. See [Contributing](../CONTRIBUTING.md#verify-a-change).
