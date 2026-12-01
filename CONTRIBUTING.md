# Contribute to Nota

Use small, focused changes with behavior and verification that a reviewer can
follow. Discuss substantial behavior changes in a GitHub issue before you
implement them.

## Prerequisites

Use [mise](https://mise.jdx.dev/) for Rust and the repository tasks.
`mise.toml` pins Rust 1.100.1. The workspace declares Rust 1.100 as the
minimum version in `Cargo.toml`.

On Linux, install the packages the [CI workflow](.github/workflows/ci.yml)
installs before it builds:

```sh
sudo apt-get update && sudo apt-get install --yes \
  libfontconfig-dev libfreetype-dev libwayland-dev libx11-xcb-dev \
  libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

Windows and macOS use the same `mise` tasks. CI runs them on `windows-2025`,
`ubuntu-26.04`, and `macos-latest`.

An AppImage also needs the linuxdeploy tool and network access to download it.
Set `LINUXDEPLOY` to that binary and `APPIMAGE_EXTRACT_AND_RUN=1`, as the CI
workflow does. Without `LINUXDEPLOY`, `mise run package` writes
`dist/Nota.AppDir` and stops there.

## Set up and run

From the repository root:

```sh
mise install
mise run setup:rust
mise run dev
```

`mise run dev` runs `cargo run -p nota-gui --locked`. It uses the normal
application data directory. Use an [isolated profile](#use-an-isolated-profile)
for tests with synthetic Notes.

A release package for the current machine is:

```sh
mise run package
```

The outputs are listed in [the README](README.md#run-nota).

A headless check of the core or the application crate does not open a window:

```sh
mise run test:core
mise exec -- cargo test -p nota-app --locked
```

## Use an isolated profile

Build the debug binary, then pass an absolute directory:

```sh
mise exec -- cargo build -p nota-gui --locked
nota_profile=$(mktemp -d)
./target/debug/nota --data-dir "$nota_profile"
```

On Windows the binary is `target\debug\nota.exe`. After `mise run package`,
the Windows app is `dist\Nota-windows-x64\Nota.exe`.

`--data-dir` must be an absolute path. Notes go in that directory, not in a
subdirectory of it. Reuse the same path to check persistence after a normal
close. If you set `CARGO_TARGET_DIR`, run the binary from that directory.

A second launch of the same profile fails on `profile.lock` and exits. Close
the first window, or choose another directory. Do not delete `profile.lock`
to bypass a running session.

AppImage checks use [the AppImage rehearsal](docs/agents/appimage-rehearsal.md).
The [verification procedure](.agents/skills/verify-nota/SKILL.md) launches this
binary for a live window.

## Verify a change

```sh
mise run verify
mise run doc
```

`verify` runs formatting, Cargo checks, Clippy, and `cargo test --workspace`.
The list is the same on Linux, Windows, and macOS. It does not build a package.

The [CI workflow](.github/workflows/ci.yml) runs `mise run verify` and then
`mise run package` on `windows-2025`, `ubuntu-26.04`, and `macos-latest`.
Each job uploads one artifact named `Nota-Windows`, `Nota-Linux`, or
`Nota-macOS`.

`mise run doc` writes API documentation under `target/doc/`. Those files are
not hand-edited or committed.

For a UI change, run the real window with an isolated profile. Check Light and
Dark Themes, wide and compact widths, the Notes drawer, keyboard focus, and
the change from side-by-side to stacked Split. Check that a saved notebook
opens in Preview and a new Note opens in Write. Headless coverage for the
shell lives in `crates/nota-gui/tests/shell.rs` and runs as part of
`mise run test`.

A passing test does not prove rendered type, focus, or spacing. Inspect the
window. A package claim needs the artifact from `mise run package`.

## Preserve the product and data contracts

Read [the architecture map](docs/architecture.md) before moving behavior
between `nota-core`, `nota-app`, and `nota-gui`. Use the domain language in
[CONTEXT.md](CONTEXT.md) and the design rules in [DESIGN.md](DESIGN.md).

Keep Search and the Note List as the primary discovery tools. Preserve stable
Note identities, merge-only Backup import, explicit Storage Recovery, and
legacy format compatibility. Keep Notes local and avoid telemetry, cloud sync,
remote Note storage, or analytics.

Keep generated packages, `dist/`, `target/`, local agent settings, and editor
state out of commits. The tracked `.agents/skills/verify-nota/` procedure is
maintained repository documentation. Preserve font and icon licenses when
changing bundled assets.

## Open a pull request

Explain the user-visible problem, the final change, and the checks you ran.
Separate automated results from manual observations and list missing tools or
unverified behavior. Add a focused behavior test when it protects a real
regression. Keep commits ordered and independently reviewable.

By contributing, you agree that your contribution is licensed under the
repository's MIT license.
