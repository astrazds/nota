<p align="center">
  <a href="docs/brand-toolkit.md#application-icon-assets">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/icons/nota-icon-dark.svg">
      <img src="assets/icons/nota-icon.svg" width="96" height="96" alt="Nota note icon with an amber folded corner">
    </picture>
  </a>
</p>

<h1 align="center">Nota</h1>

<p align="center">Local-first Markdown notes for Windows, Linux, and macOS.</p>

<p align="center">
  <a href="https://github.com/astrazds/nota/actions/workflows/ci.yml"><img alt="CI status" src="https://github.com/astrazds/nota/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
</p>

Write, read, and find your notes in one local collection. Nota has a centered
writing area, Markdown Preview, Search, Tags, pinned notes, and recoverable
deletion. Your notes stay on your computer. There are no accounts, telemetry,
or sync services.

![Nota on Windows, with Light Theme on the left and Dark Theme on the right](docs/assets/readme/nota-themes.png)

This image combines equal halves of two captures of the same note.
[Screenshot details](docs/screenshots.md) describe the capture.

Nota is written in Rust. One interface, built on [GPUI](https://gpui.rs/),
runs on all three systems.

## What’s new in 2.0.0-alpha.2

- One GPUI window on Windows, Linux, and macOS replaces the GTK and WinUI
  frontends.
- The window opens again at the size you left. Where the desktop draws no
  title bar, Nota draws one.
- Pin a Note or move it to **Recently deleted** from its row in the Notes
  drawer. To open a Search result with the keyboard, tab to it and press Enter.
- Before a Backup merge, Nota warns when the file would replace a newer local
  Note. If the merge replaces the open Note, the editor shows the imported text.
- Note dates use your local calendar day. The word count, save state, and
  Backup Health share a muted text style.

## Run Nota

Nota is in alpha. To check your build, open **Notes** and choose **About
Nota**, or run `nota --version`. Windows and macOS warn on first launch
because the packages lack a trusted signing certificate.

Download a package from a successful
[CI run](https://github.com/astrazds/nota/actions/workflows/ci.yml) on `main`:

| System | Artifact | Start it |
| --- | --- | --- |
| Windows x64 | `Nota-Windows` | Extract `Nota-windows-x64.zip` and run `Nota.exe`. |
| Linux x86_64 | `Nota-Linux` | Make `Nota-x86_64.AppImage` executable and run it. |
| macOS | `Nota-macOS` | Extract `Nota-macos-<arch>.zip` and open `Nota.app`. |

GitHub wraps each workflow artifact in its own ZIP. Extract that first.

To build from source, install [mise](https://mise.jdx.dev/) and the platform
prerequisites in [Contributing](CONTRIBUTING.md#prerequisites), then run:

```sh
git clone https://github.com/astrazds/nota.git
cd nota
mise install
mise run dev
```

`mise.toml` pins Rust. Cargo declares Rust 1.100 as the minimum version.

To build the package for your system:

```sh
mise run package
```

The package is written under `dist/`. On Linux, the AppImage needs
[linuxdeploy](https://github.com/linuxdeploy/linuxdeploy). See
[Contributing](CONTRIBUTING.md#package-the-app).

## Use your notebook

- Select **New note** or press `Ctrl+N` to start writing. Shortcuts use `Cmd`
  on macOS.
- Switch between **Write**, **Preview**, and **Split** in the footer. Split
  places the editor beside Preview in a wide window and above it in a compact
  window.
- Open **Notes** to search, filter by Tags, or show pinned notes. `Ctrl+F`
  opens the drawer with the caret in Search. Queries support words, quoted
  phrases, `title:`, `tag:`, and `is:pinned`.
- Open **Settings** for Theme and Markdown syntax. **About Nota** is in the
  **Notes** drawer footer.
- Choose **Recently deleted** in the **Notes** drawer to restore deleted notes.
- Open **Notes**, then **Backup**. **Save backup** writes active Notes,
  Recently Deleted, Theme, and Backup Health to one file.
  **Restore from backup** brings a file back.

Notes save automatically. A notebook with notes opens in Preview, and a new
note opens in Write. [The user guide](docs/usage.md) explains editing,
filtering, saving, backup confirmation, and recovery.

## Keep your data

| System | Notes directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\net.astrazds.Nota` |
| Linux | `$XDG_DATA_HOME/net.astrazds.Nota`, normally `~/.local/share/net.astrazds.Nota` |
| macOS | `~/Library/Application Support/net.astrazds.Nota` |

`nota --data-dir <path>` opens a separate notebook. Nota does not
encrypt its collection or backup files.

A notes-only backup merges into an existing collection. A complete backup
restores into an empty notebook on any system. Backup v1 and
desktop-transition v1 remain compatible with legacy `noter.*` identifiers.
To migrate from a browser-era build, use a file you exported from it. Nota
cannot read browser LocalStorage directly.

Preview shows raw HTML as text and does not load remote images. A link opens
through the system handler only when you click it. Read
[Privacy](PRIVACY.md) for storage and network details, or
[Security](SECURITY.md) to report a vulnerability.

## Contribute

```sh
mise run setup:rust
mise run verify
```

`verify` checks formatting, runs Clippy, and runs every test, including the
headless interface tests. It is the same on all three systems.

[Contributing](CONTRIBUTING.md) covers live checks, packaging, and pull
request evidence. [Documentation](docs/README.md) links the architecture,
design, domain reference, and decisions. Nota is licensed under
[MIT](LICENSE).
