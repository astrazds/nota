# One GPUI frontend in Rust

Status: Accepted and implemented. Phases 1 to 5 are on `main` ([#31](https://github.com/astrazds/nota/pull/31) to [#34](https://github.com/astrazds/nota/pull/34)). Phase 6 rewrote the guides. Real code signing, screen-reader checks, and runs on Linux and macOS desktops are open.

Nota has two frontends: Relm4/GTK4 on Linux and C#/WinUI 3 on Windows. Each
embeds a webview for Preview. This record proposes one Rust frontend built on
[GPUI](https://gpui.rs/) for Windows, Linux, and macOS. It supersedes the
frontend choices in [ADR-0009](0009-relm4-native-replacement.md) and
[ADR-0012](0012-windows-native-frontend.md). The storage and format decisions
in those records stay active.

## Why the rewrite is smaller than it sounds

`nota-core` and `nota-app` are already Rust with no toolkit dependency.
`Session::apply` takes a `Command` and returns a `Frame`, and `Frame` holds
everything a shell paints. The rewrite replaces the shells and keeps that
contract.

| Stays | Goes |
| --- | --- |
| `nota-core` (domain, Search, Tags, formats, Markdown editing) | `crates/nota-desktop` (Relm4, GTK CSS, WebKitGTK), about 4,700 lines |
| `nota-app` (`Session`, `AppModel`, `NativeStore`, `PersistenceWorker`) | `crates/nota-ffi` (C ABI, the only `unsafe` in the workspace) |
| `collection.json`, `collection.previous.json`, Backup v1, desktop-transition v1 | `windows/` (C#, XAML, .NET SDK, WebView2), about 1,800 lines |
| `profile.lock` and Storage Recovery | The JSON command wire, the HTML Preview document, Meson, GResource |

An existing profile opens unchanged, because no storage code changes.

## Decision

### Dependencies

Depend on `gpui-kit` with an exact version pin, and commit `Cargo.lock`.
`gpui-kit` re-exports GPUI and pins the matching snapshot.

The official `gpui` crate on crates.io is 0.2.2 from October 2025 and ships
drawing primitives only. Nota needs a multi-line editor with undo, input
methods, and selection, plus a Markdown renderer. `gpui-kit` 0.12.0 provides
both on `gpui-pre` 0.3.15, a published snapshot of Zed's GPUI. Writing those
two components on bare GPUI is the larger risk.

The cost is a dependency on a third-party snapshot that releases weekly and
states that GPUI's API can change between snapshots. Upgrades are deliberate
pull requests. The shell stays thin so that a different component layer would
touch one crate.

### Workspace

```text
crates/nota-core   domain, unchanged
crates/nota-app    Session, storage, recovery; loses the JSON wire and HTML Preview
crates/nota-gui    the GPUI shell; builds the `nota` binary on every platform
```

`unsafe_code = "forbid"` then holds for the whole workspace with no exception.

### Shell shape

One root view owns the `Session` and the latest `Frame`.

```rust
struct Shell {
    session: Session,
    frame: Frame,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    search: Entity<InputState>,
    tags: Entity<InputState>,
}

impl Shell {
    fn dispatch(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>);
}
```

`dispatch` is the only path into the `Session`. It calls `Session::apply`,
stores the returned `Frame`, reconciles the editors, and calls `cx.notify()`.
Child views are functions of `&Frame` and send `Command` values back.

- The editors keep their own text, selection, and undo history. `dispatch`
  replaces editor text only when the selected Note UUID changes or when
  `Effect::Edit` returns a formatting result.
- `Session::apply` runs on the UI thread. `PersistenceWorker` already moves
  disk writes off it. The worker's completion callback sends a message that
  the shell turns into `Command::Snapshot`.
- The window close handler calls `Session::flush` and keeps the window open
  when the flush fails.
- A second launch fails on `profile.lock` and shows that error. GTK
  activation of the first window is dropped.

### What becomes simpler

- The editor reports selection in UTF-8 byte offsets, which is what
  `ByteSelection` takes. `TextSelection::Utf16`, `FormatEdit::caret_utf16`,
  and both offset converters are deleted.
- `commands!` becomes a plain `enum Command`. `decode_command`,
  `Session::execute_json`, `Session::reply_json`, and `OpenOptionsJson` are
  deleted with their only caller.
- `edit_sequence` existed because WinUI edits crossed a queue. In one process
  an edit and its `Frame` cannot arrive out of order. Remove it after cutover
  if no test needs it.
- Width, palette, and font rules have one owner. The GTK and WinUI copies and
  the Preview CSS collapse into `nota-gui/src/theme.rs`.

### Preview without a webview

Render Preview with GPUI elements. No webview ships.

Start with the `gpui-kit` Markdown view. It covers tables, footnotes, task
lists, and strikethrough. The current content policy must hold in the new
renderer:

| Current rule | New enforcement |
| --- | --- |
| Raw HTML in a Note is shown as text | `MarkdownExtensions::default().raw_html(false)`. The spike confirmed it. |
| No network requests | Nota installs no HTTP client, so GPUI cannot fetch a remote image. `data:` images decode in place. |
| Links open only on user activation, and only `http`, `https`, `mailto` | `on_link_click` calls `external_navigation_target`, then `cx.open_url`. |
| A leading H1 that repeats the Note Title is hidden | Strip it from the source before rendering. Keep the rule in `nota-core`. |

If the Markdown view cannot meet the image rule, write a small renderer in
`nota-gui` from the `pulldown-cmark` events that `nota-core` already filters.
`render_markdown_preview_body` and its HTML tests are deleted in either case.

### Platforms

| Platform | Renderer | Verified by |
| --- | --- | --- |
| Windows x64 | Win32, DirectWrite | Local runs and CI |
| Linux X11 and Wayland | Blade | CI and a live session |
| macOS | Metal | CI only until someone runs it on a Mac |

macOS needs a default profile path, `~/Library/Application Support/net.astrazds.Nota`.
Web and mobile are out of scope.

### Packaging

- Windows: `cargo build --release`, then the same unsigned ZIP. The .NET
  runtime and the WebView2 dependency go away.
- Linux: the AppImage stays the first artifact ([ADR-0010](0010-appimage-first-native-distribution.md)).
  It no longer bundles GTK or WebKitGTK. A `mise` task replaces Meson.
- macOS: an unsigned `.app` bundle. Signing is separate work.

## Migration plan

The plan was to work on one integration branch and to keep `main` on GTK and
WinUI until the cutover gate. Andrejs merged phases 1 to 3 early, on
2026-12-01. `main` now builds only the GPUI app, and it has no packaging
until phase 5. The last GTK and WinUI source is at commit `9f6834d`.

| Phase | Work | Check before the next phase |
| --- | --- | --- |
| 0. Spike | Editor and Markdown view in one window, outside the repo. | The five gates below. |
| 1. Subtract | Delete `nota-desktop`, `nota-ffi`, `windows/`, Meson, the JSON wire, and `preview.rs` HTML. | `cargo test -p nota-core -p nota-app` passes with only two crates. |
| 2. Skeleton | `nota-gui` opens a `Session`, lists Notes, selects one, edits in Write, and saves. | Edit, close, reopen: the edit is in `collection.json`. A fixture profile from the current release opens. |
| 3. Slices | One slice per row of the feature list below. | A headless GPUI test per slice, plus a live run. |
| 4. Visual system | Palette, bundled fonts, reading measure, Light and Dark. | Screenshots against [DESIGN.md](../../DESIGN.md) in both themes at 560, 760, and wide. |
| 5. Platforms | CI for three hosts, packaging tasks, one `verify` list. | Each artifact launches on a clean machine or runner. |
| 6. Cutover | Rewrite the architecture guide, DESIGN.md, CONTEXT.md, and user guide. | Full parity checklist. A screen reader names every control. |

Phase 3 slices, in order: Preview and Split with `LayoutFrame`; Formatting
Tools; Search, Tags, and Pinned; Quick Capture and focus; delete, Recently
Deleted, and confirmations; **Backup / Export** and **Import / Restore**;
Storage Recovery; Settings, Theme, and Markdown help; Global Notification;
the close-time flush.

### Spike gates

1. The dependency tree builds on Windows and Linux with the repo toolchain.
2. One formatting replace is one undo step, with byte offsets.
3. Raw HTML in a Note renders as text, and no image triggers a request.
4. Japanese input composes, and the bundled fonts render.
5. Narrator and Orca read the editor and a button by name.

A failed gate 2 or 5 stops the migration. A failed gate 3 selects the
fallback renderer.

### Phase 1 status

Phase 1 is done on the `gpui-frontend` branch. The workspace has two crates
and builds on Rust 1.100.1. `fmt`, `check`, `clippy`, `test`, and
`check:no-wasm` pass. The branch has no runnable app until phase 2.

These items wait for a later phase:

- `check:labels` is removed, because no UI source exists to check
  [the user guide](../usage.md) against. Phase 6 left it removed.
- The AppImage and Windows packaging scripts are removed. Phase 5 writes new
  ones.
- `data/net.astrazds.Nota.desktop` still names `nota-desktop`.
- The guides, DESIGN.md, CONTEXT.md, and the issue templates still describe
  GTK and WinUI. Phase 6 rewrites them.

### Phase 2 status

Phase 2 is done on the `gpui-frontend` branch. `crates/nota-gui` builds the
`nota` binary. `mise run dev` starts it, and `--data-dir` selects a profile.

The skeleton has a top bar, a Note List panel, a title field, a body editor,
and a status line. It has no Preview, Search, Tags, Recently Deleted, Backup,
Storage Recovery, Settings, Theme, or drawer overlay. Those are the phase 3
slices.

Checks that ran on Windows:

- Three headless tests in `crates/nota-gui/tests/skeleton.rs` click and type
  in a real `Shell`. They cover a typed Note reaching `collection.json`, a
  release-format profile opening and selecting by click, and a failed flush
  keeping the window open.
- A live run on a copy of the fixture profile typed into the body, showed
  `saved` two seconds later, and exited on close. The edit was on disk before
  the close.

Linux: `cargo check -p nota-gui --all-targets` passes in WSL. A linked Linux
binary of this crate was not built, because WSL lacks `libxkbcommon-x11`.

Findings for later phases:

- The profile fixture was written by the storage code on this branch. That
  code has no diff from `main`, so the file has the release format.
- The headless tests do not connect the background save notifications. The
  GPUI test scheduler rejects a wake-up from the save thread. Only the live
  run covers that path.
- GPUI delivers an editor's change event when the current update ends. A
  test must type and flush in separate `update_window` calls.
- `main` opens the `Session` before the window. A failed open prints to
  standard error and exits. A second launch needs a visible message.

### Phase 3 status

Done: Preview and Split with `LayoutFrame`.

- `nota_core::markdown_preview::preview_markdown` returns the Markdown that
  Preview renders. It leaves out a leading top-level heading that repeats the
  Note Title. The HTML renderer and its tests are deleted.
- The shell draws Write, Preview, and Split from `Frame::layout`. The footer
  holds the word count, the View Mode Controls, and the Save Status.
- A link click calls `external_navigation_target` directly. The
  `ExternalNavigation` command and `Effect::External` are deleted.
- Headless tests cover the opening view mode, the repeated title, mode
  switching, Split geometry above and at 560 pixels, raw HTML as text, and
  the link policy.
- A live run on Windows drew emphasis, strikethrough, a task list, a table, a
  quote, and a code block. A remote image made no connection to a local
  listener.

Open in this slice: Preview uses the default theme and font sizes. The
18, 15, and 14 pixel Preview sizes belong to the visual system phase.
Footnotes were not checked in the live run.

Done: Formatting Tools.

- Eight text buttons sit between the Note Title and the body while the
  Writing Surface shows. One table, `FORMATTING`, lists them.
- A click sends `Command::Format` with the editor's byte selection, then
  replaces only that selection. Headless tests show that one undo removes
  the format, that typing continues in the editor, and that the buttons hide
  in Preview.
- The buttons have text labels. The bundled icons belong to the visual
  system phase.

Done: Search, Tags, and Pinned.

- The Notes drawer has Search, the **All notes** and **Pinned** filters, a
  removable Tag filter, and the Tag cleanup prompt. A pinned row is marked.
- Note Metadata sits below the Note Title: Tags that filter on click,
  **Edit tags**, the modification date, and **Pin note**.
- Tag editing accepts the first matching existing Tag as a suggestion.
  Enter or **Done** ends editing.
- The shell is split into `shell.rs` for state and `shell/drawer.rs` and
  `shell/editor.rs` for views.
- Headless tests cover Search and its reset on Quick Capture, both filters,
  Tag editing with a suggestion, pinning, and the saved file.

Open in this slice:

- Search runs on every change. `SEARCH_DEBOUNCE_MS` is unused, because the
  `Session` call is synchronous. Measure on a large collection before
  adding a delay.
- Match Snippets show as plain text. `Frame` rows carry no highlight ranges.
- The Search Hint is not built.
- An element is visible to `try_find` only after `test_support()`. A test
  that asserts absence must also assert presence somewhere.

Done: delete, Recently Deleted, and confirmations.

- `shell/dialog.rs` draws `Frame::confirm` as a modal. It covers the
  window, keeps Tab inside, closes on Escape, and starts with focus on
  **Cancel**. The Backup and Storage Recovery slices reuse it.
- Note Metadata gains **Move to recently deleted**. The drawer gains a
  collapsed **Recently deleted** section with **Restore**, **Delete**, and
  **Clear All**.
- Headless tests cover the prompt text, focus on Cancel, a blocked click
  behind the dialog, Enter and Escape as Cancel, restore, permanent delete,
  Clear All, and the saved file. A live run showed the dialog.

Open in this slice:

- The dialog has no dialog role for screen readers.
- Focus returns to the earlier control when the dialog closes. No test
  asserts it.
- Painted-text assertions see `Label` and `TextView`, and the element path
  ends at the focus trap id, not the inner `div` id.

Done: Backup.

- Product decision, 2026-12-01: the names **Backup / Export** and
  **Import / Restore** are retired. One **Backup** control opens a Backup
  panel with Backup Health and two actions, **Save backup** and
  **Restore from backup**. Both stay, because one writes a file and the
  other reads one.
- **Save backup** asks for a path with the native save dialog and sends
  `Command::ExportNotebook`. **Restore from backup** asks for a file, reads
  it off the UI thread, and sends `Command::ImportNotebook`. The existing
  confirmation dialog shows the Backup Import Preview.
- The permanent-delete prompt in `nota-core` and CONTEXT.md use the new
  names. The user guide still uses the old ones until phase 6.
- Headless tests answer the file dialogs through the GPUI test platform.
  They cover the saved file, Backup Health, a cancelled dialog, an
  unreadable file, and a restore into an empty notebook.

Open in this slice: the native file dialogs were not opened in a live run.

Done: Storage Recovery.

- A recovery panel opens when `Frame::recovery` is set. It has no dismiss.
  It offers **Restore Previous Snapshot**, **Restore from backup**, and
  **Start Empty**, and shows the reason the collection could not be read.
- **Restore Previous Snapshot** is disabled when no snapshot exists. Focus
  starts on it, or on **Restore from backup** when it is disabled.
- A confirmation draws above the recovery panel. Cancelling a restore
  returns to the panel.
- Headless tests cover all three actions, the blocked window, Escape doing
  nothing, and the quarantined corrupt bytes. In a live run, closing the app
  during recovery left the corrupt file unchanged.

Done: Settings, Theme, Markdown help, and About Nota.

- The shell applies `Frame::theme` to the window. **System** follows the
  operating system and updates when it changes. Until this slice the window
  was always light.
- **Settings** in the top bar opens a panel with **Light**, **Dark**, and
  **System**, and the Markdown syntax from `MARKDOWN_CHEATSHEET_SECTIONS`.
- **About Nota** in the drawer footer shows the version, the data directory,
  Backup Health, and the quarantine state.
- `Panel` names the panel the user opened: Backup, Settings, or About. One
  modal frame draws all of them.
- Headless tests cover the theme switch, the stored preference, the syntax
  list, Escape, and the About fields. A live run followed a dark system
  theme, switched to Light, and stored it.

Open in this slice:

- The palettes are the kit defaults. Nota's Light and Dark palettes belong
  to the visual system phase.
- A selected button does not report its state to assistive technology. This
  affects the Theme, View Mode, and filter buttons.
- `preferences.json` holds a window size. The shell opens at a fixed size
  and does not read or write it.

Done: Quick Capture, focus, and Global Notification.

- The Notes drawer is an overlay. It does not move the reading column, and
  it fills the width when `LayoutFrame::drawer_fills_width` is set. A
  backdrop blocks the editor, and a click on it closes the drawer.
- Opening the drawer moves focus to Search. Closing it, with Escape or a
  click outside, returns focus to the earlier control. `move_focus` serves
  the drawer and the modals.
- Quick Capture puts the caret in the Note Title through
  `Session::take_focus_title`.
- Ctrl+N captures a Note. Ctrl+F opens the drawer on Search. On macOS the
  modifier is Command. The shell handles both before the editor does.
- A Global Notification shows at the top right in a `LiveRegion`, so
  assistive technology announces it. It leaves after three seconds or on
  **Dismiss**.
- Headless tests cover the caret after Quick Capture, both shortcuts, the
  blocked editor, focus return, Escape, and the notification timer.

Every phase 3 slice is done. Items left open by the slices are listed above
under each slice.

### Phase 4 status

Done: palette, fonts, and type.

- `crates/nota-gui/src/theme.rs` owns the visual system. It registers the
  bundled TrueType fonts and holds the Light and Dark palettes, taken from
  the removed `nota.css` and Preview CSS.
- `theme::apply` switches the kit theme mode and then writes Nota's colors
  and font families through `Theme::update`. Writing through
  `Theme::global_mut` did not hold, because the kit keeps derived tokens.
- Gelasio sets the Note Title, the Write body, and Preview prose. Source
  Sans 3 sets the controls. Source Code Pro sets code and the Split editor.
- The Note Title uses `LayoutFrame::title_px`. The Write body uses
  `LayoutFrame::body_px`. Preview uses 18, 15, or 14 pixels with a 1.9 line
  height.
- The WOFF2 fonts are deleted. Only the webviews read them.

Checks: a headless test asserts the Light and Dark background colors and the
font family names. Live runs on Windows showed both themes, the drawer, and
the fonts. The headless text system does not load fonts, so only the live
runs show that they render.

Done: icons, quiet controls, and layout insets.

- `glyphs!` in `theme.rs` declares each control icon once and embeds its
  Lucide file from `assets/icons/ui`. `Icons` serves them to GPUI. Nota does
  not ship the kit's full icon catalog.
- Icon-only buttons carry a tooltip and an accessible name: Settings, the
  eight Formatting Tools, delete, and pin.
- Controls are borderless. **New note** is the one primary button, in Warm
  Capture Yellow. Tags draw as links.
- The editor uses `LayoutFrame::writing_insets`, and Preview uses
  `preview_insets` inside its pane, so Split stays equal. A headless test
  caught the unequal split that outer padding caused.

Checks: live runs on Windows at 1180, 760, and 560 logical pixels, in Light
and Dark, in Preview and Split.

- The drawer, the panels, and the notification use the same quiet buttons.
  **Delete** and **Clear All** in Recently Deleted use the theme's red.
  Dialog and Storage Recovery actions keep a visible outline.
- The Note Title lines up with the body text at every width.

Phase 4 is done, with one recorded difference from DESIGN.md: Preview
headings use Gelasio, not Source Sans 3. The kit's Markdown style has no
per-heading font, and a custom heading renderer is not worth its cost for
this. Phase 6 updates DESIGN.md to match, unless the decision changes.

### Phase 5 status

- `crates/xtask` packages the app. `mise run package` builds the release
  binary, runs `nota --version` to check that it starts, and writes the
  package for the host under `dist/`.
  - Windows: `Nota-windows-x64.zip` with `Nota.exe` and the licenses.
  - Linux: `Nota.AppDir`, and `Nota-x86_64.AppImage` when `LINUXDEPLOY`
    names the linuxdeploy tool. linuxdeploy bundles the shared libraries.
  - macOS: `Nota-macos-<arch>.zip`, which holds an unsigned `Nota.app`.
- `nota --version` prints the version and exits without opening a window.
- macOS profiles live in `~/Library/Application Support/net.astrazds.Nota`.
- CI verifies and packages on Windows, Ubuntu, and macOS, and uploads each
  package.
- `mise run verify` is a plain task list. The Python scripts under
  `build-aux` are deleted, including the leftover `check:no-wasm`.
- The desktop file and the AppStream metadata name the `nota` binary.

Checked on Windows: `mise run verify` passes. `mise run package` wrote a
10.9 MB ZIP that holds a 29 MB `Nota.exe`. The extracted app started on a
new profile and exited cleanly. The packaging tool and the storage crate
lint clean for the Linux and macOS targets.

Merged in [#33](https://github.com/astrazds/nota/pull/33). CI built and
uploaded a package on Windows, Ubuntu, and macOS. The app compiled on macOS
on the first attempt.

Done after that:

- The window opens at the size in `preferences.json` and stores its size on
  close. A stored size below 360 by 400 logical pixels is raised. A maximized
  window stores its restored size.
- The Windows executable carries the Nota icon, embedded by
  `crates/nota-gui/build.rs`.
- The macOS bundle gets `Nota.icns`, built with `sips` and `iconutil`, and
  an ad-hoc signature from `codesign`.
- The window sets its application id, which Linux desktops match against the
  desktop file.

Checked on Windows: two headless tests cover the stored size. The packaged
executable shows the Nota icon, opens at a stored 900 by 640, and stores the
same size on close. The macOS icon and signature steps ran in CI on
[#34](https://github.com/astrazds/nota/pull/34), and the job passed. Nobody
has opened that bundle to look at the icon.

Open in phase 5:

- No package is signed with a real certificate, and the macOS app is not
  notarized. Windows and macOS warn on first launch. Signing needs a Windows
  code-signing certificate and an Apple Developer ID.
- Nobody has launched the AppImage or the macOS app on a real desktop.

### Phase 6 status

Done: the guides describe the GPUI app.

- Rewritten: the README, CONTRIBUTING.md, DESIGN.md, the
  [architecture guide](../architecture.md), the [user guide](../usage.md),
  the documentation index, the theme screenshot and its page, and the
  `verify-nota` skill with its feature recipes.
- Updated in place: CONTEXT.md, PRODUCT.md, PRIVACY.md, SECURITY.md, the
  brand toolkit, the font sources, the agent domain guide, the ADR index, and
  the issue templates. The templates now ask for the operating system and no
  longer ask for a frontend.
- Removed: the Windows guide, the AppImage rehearsal, and the three dated
  verification records for GTK and WinUI, with their images. They describe
  frontends that are gone. They remain in the Git history.
- DESIGN.md now says that Preview headings use Gelasio. That settles the
  difference recorded under phase 4.

The parity checklist compares the app with the feature list of the last GTK
and WinUI release. "Test" means a headless test in
`crates/nota-gui/tests/shell.rs`. "Live" means a run of the real app on
Windows. "Partly" means the live run showed the surface and did not
exercise every action. No row has a live run on Linux or macOS.

| Feature | Test | Live |
| --- | --- | --- |
| A release-format profile opens | Yes | Yes |
| Write, autosave, and the close-time flush | Yes | Yes |
| Preview and Split, with stacking at 560 | Yes | Yes |
| Raw HTML as text and the link policy | Yes | No |
| Formatting Tools as one undo step | Yes | Partly |
| Search, Tag and Pinned filters | Yes | Partly |
| Tag editing with a suggestion, and pin | Yes | No |
| Tag cleanup | No | No |
| Quick Capture, shortcuts, and focus return | Yes | Partly |
| Delete, Recently Deleted, and Clear All | Yes | Partly |
| Save backup and Restore from backup | Yes | Partly. The file dialogs were not opened. |
| Storage Recovery, all three actions | Yes | Partly. The panel showed, and closing left the corrupt file unchanged. |
| Settings, Theme, and Markdown syntax | Yes | Yes |
| About Nota | Yes | No |
| Global Notification | Yes | No |
| Palette and fonts in Light and Dark | Colors and family names | Yes |
| Window size is remembered | Yes | Yes |
| Package starts | `nota --version` in CI on three hosts | Windows ZIP only |

Differences from the last GTK and WinUI release that stay:

- The Note List shows a match snippet as plain text. GTK highlighted the
  match.
- Search runs on every keystroke. GTK waited 200 milliseconds.
- There is no Search Hint.
- There is no Note actions menu. Pin and delete are buttons below the Note
  Title and on each Note List row. **Edit tags** stays below the Note Title.
- Strikethrough and Insert table are formatting buttons, not menu items.
- Backup has two actions with new names: **Save backup** and
  **Restore from backup**.
- A second launch on the same profile exits with a message. GTK activated the
  running window.
- Linux has no single-instance activation and no D-Bus name.

Open in phase 6:

- No screen reader has named the controls. The gate asked for that. Every
  control has an accessible name in code, a selected button does not report
  its state, and a panel has no dialog role.
- No input method was tried. The spike showed that the editor draws Japanese
  text and did not test composing.
- A packaged build ran on Fedora 45 with GNOME on Wayland on 2026-12-03.
  That window had no title bar. Nota now draws one where the desktop draws
  none. The checklist above has no complete Linux pass, and the app has not
  run on a macOS desktop.

## Risks

- **Snapshot dependency.** `gpui-kit` tracks unreleased Zed code. A stalled
  project would leave Nota on an old snapshot.
- **Accessibility.** GTK and WinUI have mature screen reader support.
  `gpui-kit` states AccessKit support. Gate 5 tests it.
- **Native feel.** Menus, text fields, and scrolling are drawn by GPUI, not
  the platform. File dialogs stay native.
- **A GPU is required.** A machine without a working graphics driver cannot
  run the app. Decide on a fallback before release.
- **Markdown differences.** The new parser is not `pulldown-cmark`. Some
  Notes will render differently. Record the differences in phase 3.
- **macOS is unverified** until it runs on real hardware.

## Alternatives

Keep both frontends. This costs nothing now and keeps mature accessibility.
It keeps two UI codebases, two webviews, and a C ABI.

Use GTK4 on Windows. ADR-0012 rejected it because WebKitGTK is Linux-only. A
native Preview would remove that objection, but GTK on Windows still needs a
bundled runtime.

Use official `gpui` 0.2.2 and write the editor. This removes the snapshot
dependency and adds a text editor to maintain.

## Spike results

A throwaway crate outside the repo ran on Windows 11 x64 on 2026-12-01. It
depends on `gpui-kit` 0.12.0 and shows a `Textarea` beside
`TextView::markdown` with `MarkdownExtensions::default().raw_html(false)`.

| Gate | Result |
| --- | --- |
| 1. Builds | Windows: passes on Rust 1.100.1. It fails on 1.98.1 and 1.99.0, because `gpui-pre-macros` calls `str::trim_prefix`. Linux (Ubuntu 26.04 in WSL): all 518 crates compile. The default X11 build fails to link without the system package for `libxkbcommon-x11`. A Wayland build links and the process stays up for 10 seconds under WSLg. A drawn Linux window was not observed. |
| 2. Undo and byte offsets | Passes in a headless GPUI test. The test types `héllo wörld`, selects bytes `7..13`, and applies `apply_markdown_command` from `nota-core` with `TextareaState::replace`. One undo removes the format, a second removes the typing, and two redos restore both. |
| 3. Raw HTML and images | Passes. `<b>raw</b>` and an `<img>` tag render as text. A Markdown image that points at a local listener produced zero connections in 16 seconds and drew nothing. |
| 4. Input methods and fonts | Fonts pass: Gelasio, Source Code Pro, and Source Sans 3 register from the bundled TTF files and render. The editor draws Japanese text. Composing through an input method was not tested. |
| 5. Screen readers | Partly passes. Windows UI Automation reports the button as `New note` and the editor as an Edit named `Note body` with Text and Value patterns. Narrator speech and Orca were not tested. |

Findings that change the plan:

- `TextareaState::set_value` clears undo history. A formatting action must
  replace only the selected range with `replace`. Use `set_value` only when
  the selected Note changes.
- `gpui-kit` 0.12.0 has an `x11` feature and no `wayland` feature. Wayland
  needs a direct dependency on `gpui-pre-platform` with `wayland`, pinned to
  the same snapshot.
- The Linux build needs the `libxkbcommon-x11` development package. Add it
  to CI and to CONTRIBUTING.md.
- UI Automation listed no Invoke pattern on the button. Check that Narrator
  can activate buttons before cutover.
- Plain text drawn in a `div` did not appear in the accessibility tree. Give
  list rows, status text, and the Note header explicit accessible names.

The window drew a heading, emphasis, a task list with checkboxes, a table, a
fenced code block, and a footnote. The debug executable is 56 MB. A release
size was not measured.

The repo pins Rust 1.98.1 in `mise.toml` and declares `rust-version = "1.95"`.
Phase 1 must raise both to 1.100 or later.
