<p align="center">
  <a href="docs/brand-toolkit.md#application-icon-assets">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/icons/nota-icon-dark.svg">
      <img src="assets/icons/nota-icon.svg" width="96" height="96" alt="Nota note icon with an amber folded corner">
    </picture>
  </a>
</p>

<h1 align="center">Nota</h1>

<p align="center">Local-first Markdown notes for Linux, Windows, and macOS.</p>

<p align="center">
  <a href="https://github.com/astrazds/nota/actions/workflows/ci.yml"><img alt="CI status" src="https://github.com/astrazds/nota/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
</p>

Write, read, and find your notes in one local collection. Nota has a centered
writing area, Markdown Preview, Search, Tags, pinned notes, and recoverable
deletion. Your notes stay on your computer. There are no accounts, telemetry,
or sync services.

![Nota on Windows, with Light Theme on the left and Dark Theme on the right](docs/assets/readme/nota-themes.png)

This image is a Windows capture from 6 October 2026, before the current shell.
[Screenshot details](docs/screenshots.md) describe the file.

Nota is one window, built with GPUI, on Linux, Windows, and macOS. The window
shares the Rust note model, Markdown rules, and storage formats.

## Run Nota

The current version is `2.0.0-alpha.1`. This is a native alpha, not a stable
release. Packages are unsigned.

On a successful [CI run](https://github.com/astrazds/nota/actions/workflows/ci.yml),
download the artifact for the host you want.

| Artifact | File inside it | What you run |
| --- | --- | --- |
| `Nota-Windows` | `Nota-windows-x64.zip` | `Nota.exe` |
| `Nota-Linux` | `Nota-x86_64.AppImage` | `Nota-x86_64.AppImage` |
| `Nota-macOS` | `Nota-macos-<arch>.zip` | `Nota.app` |

Extract the workflow artifact, then extract the package inside it. Keep the
extracted files together.

To build from source, install [mise](https://mise.jdx.dev/) and the platform
packages in [Contributing](CONTRIBUTING.md#prerequisites), then run:

```sh
git clone https://github.com/astrazds/nota.git
cd nota
mise install
mise run dev
```

`mise run dev` starts the `nota` binary. `mise.toml` pins Rust 1.100.1.
`Cargo.toml` declares Rust 1.100 as the minimum version.

To package the app for the machine you are on:

```sh
mise run package
```

The package is written under `dist/`.

- Windows writes `dist/Nota-windows-x64.zip`. The folder beside it contains `Nota.exe`.
- Linux writes `dist/Nota.AppDir`. It also writes `dist/Nota-x86_64.AppImage` when `LINUXDEPLOY` names the linuxdeploy tool.
- macOS writes `dist/Nota-macos-<arch>.zip`, which holds `Nota.app`.

See [the AppImage rehearsal](docs/agents/appimage-rehearsal.md) before you treat
a Linux package as checked.

## Use your notebook

- Select **New note** or press `Ctrl+N` to start writing. On macOS the modifier is Command.
- Switch between **Write**, **Preview**, and **Split** in the footer. Split places the editor beside Preview in wide windows and stacks them in compact windows.
- Open **Notes** to search, filter by Tags, or select a pinned note. `Ctrl+F` opens the drawer and focuses Search. Queries support words, quoted phrases, `title:`, `tag:`, and `is:pinned`.
- Open **Settings** for Theme and Markdown syntax. **About Nota** is in the Notes drawer footer.
- Expand **Recently deleted** in the Notes drawer to restore deleted notes.
- Open **Notes**, then **Backup**. **Save backup** writes active Notes, Recently Deleted, Theme, and Backup Health. **Restore from backup** brings a file back.

Notes save automatically. Existing collections open in Preview, and new notes
open in Write. The Notes drawer overlays the page without shifting the reading column.
[The user guide](docs/usage.md) explains editing, filtering, saving, backup
confirmation, and recovery.

## Keep your data

Linux stores data under `$XDG_DATA_HOME/net.astrazds.Nota`, normally
`~/.local/share/net.astrazds.Nota`. Windows uses
`%LOCALAPPDATA%\net.astrazds.Nota`. macOS uses
`~/Library/Application Support/net.astrazds.Nota`.
An absolute `--data-dir` selects another profile on every platform.
Nota does not encrypt its collection or exported files.

**Save backup** writes one complete notebook. **Restore from backup** merges
a notes-only file. A complete notebook replaces the destination only when
that notebook is empty. Backup v1 and desktop-transition v1 remain compatible
with legacy `noter.*` identifiers. To migrate from a browser-era build, use a
previously exported file. Nota cannot read browser LocalStorage directly.

Preview draws Markdown in the window. It shows raw HTML as text and does not
load remote images. Allowed links you activate open through the system handler.
Read [Privacy](PRIVACY.md) for storage and network details, or
[Security](SECURITY.md) to report a vulnerability.

## Contribute

```sh
mise run setup:rust
mise run verify
```

`mise run verify` runs formatting, Cargo checks, Clippy, and the workspace
tests on Linux, Windows, and macOS. [Contributing](CONTRIBUTING.md) covers
isolated profiles, packaging, and pull request evidence.
[Documentation](docs/README.md) links the architecture, design, domain
reference, and historical decisions. Nota is licensed under [MIT](LICENSE).
