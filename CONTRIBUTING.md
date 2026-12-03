# Contribute to Nota

Use small, focused changes with behavior and verification that a reviewer can
follow. Discuss a substantial behavior change in a GitHub issue before you
implement it.

## Prerequisites

Use [mise](https://mise.jdx.dev/) for Rust and the repository tasks.
`mise.toml` pins the toolchain. The workspace declares its minimum Rust
version in `Cargo.toml`.

Each system also needs a C toolchain:

- **Windows:** Visual Studio Build Tools with the C++ workload and a Windows
  SDK.
- **macOS:** the Xcode command line tools.
- **Linux:** a C and C++ compiler, `pkg-config`, and the development packages
  for Fontconfig, FreeType, Wayland, XCB, and xkbcommon. On Ubuntu:

  ```sh
  sudo apt-get install libfontconfig-dev libfreetype-dev libwayland-dev \
    libx11-xcb-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
  ```

  On Fedora 45:

  ```sh
  sudo dnf install gcc gcc-c++ pkgconf-pkg-config fontconfig-devel \
    freetype-devel wayland-devel libX11-devel libxcb-devel \
    libxkbcommon-devel libxkbcommon-x11-devel
  ```

  Package names vary by distribution.

## Set up and run

From the repository root:

```sh
mise install
mise run setup:rust
mise run dev
```

`mise run dev` starts Nota on your normal application data directory. Use an
[isolated profile](#use-an-isolated-profile) for tests with synthetic Notes.

A check of the core or the application layer does not need a display:

```sh
mise run test:core
mise exec -- cargo test -p nota-app --locked
```

## Use an isolated profile

`--data-dir` takes a folder path and keeps a run away from your own Notes.

On Linux or macOS:

```sh
nota_profile=$(mktemp -d)
mise exec -- cargo run -p nota-gui --locked -- --data-dir "$nota_profile"
```

On Windows, in PowerShell:

```powershell
$notaProfile = Join-Path ([System.IO.Path]::GetTempPath()) ('nota-verify-' + [guid]::NewGuid())
mise exec -- cargo run -p nota-gui --locked -- --data-dir "$notaProfile"
```

Use synthetic Notes. Keep the profile until you have compared its
`collection.json` after a restart. The
[verification procedure](.claude/skills/verify/SKILL.md) describes a
full live run.

## Verify a change

```sh
mise run verify
mise run doc
```

`verify` runs the format check, Clippy with `-D warnings`, and
every workspace test. It is the same on Windows, Linux, and macOS, and it is
what [CI](.github/workflows/ci.yml) runs on all three.

The interface tests in `crates/nota-gui/tests/shell.rs` run headless. They
click, type, and press keys in the real shell on a temporary profile. Add one
when you change interface behavior. They do not load fonts or draw pixels.

For an interface change, also run the real app:

- Check Light and Dark Themes, and wide and compact windows.
- Check the **Notes** drawer, keyboard focus, selection, and the change from
  side-by-side to stacked Split at 560 pixels.
- Check that a saved notebook opens in Preview and a new Note opens in Write.
- Close and reopen the app, and compare the saved collection.

A passing headless test does not prove how something looks, and a run on one
operating system does not prove another.

`mise run doc` writes API documentation under `target/doc/`. Do not edit or
commit it.

## Package the app

```sh
mise run package
```

The task builds the release binary, runs `nota --version` to check that it
starts, and writes the package for your system under `dist/`.

| System | Output |
| --- | --- |
| Windows | `Nota-windows-x64.zip` with `Nota.exe` and the licenses |
| Linux | `Nota.AppDir`, and `Nota-x86_64.AppImage` when `LINUXDEPLOY` names the [linuxdeploy](https://github.com/linuxdeploy/linuxdeploy) tool |
| macOS | `Nota-macos-<arch>.zip` with `Nota.app`, signed ad hoc |

No package has a real signature, and the macOS app is not notarized. For a
packaging change, start the packaged app on a new profile and say in the pull
request which systems you ran it on.

## Preserve the product and data contracts

Read [the architecture guide](docs/architecture.md) before you move behavior
between `nota-core`, `nota-app`, and `nota-gui`. Use the domain language in
[CONTEXT.md](CONTEXT.md) and the design rules in [DESIGN.md](DESIGN.md).

Keep Search and the Note List as the primary discovery tools. Preserve stable
Note identities, merge-only Backup import, explicit Storage Recovery, and
legacy format compatibility. Keep Notes local. Do not add telemetry, cloud
sync, remote Note storage, or analytics.

Keep `dist/`, `target/`, local agent settings, and editor state out of
commits. The tracked `.claude/skills/verify/` procedure is maintained
repository documentation. Preserve the font and icon licenses when you change
bundled assets.

## Open a pull request

Explain the user-visible problem, the final change, and the checks you ran.
Separate automated results from manual observations, and list missing tools
or unverified behavior. Add a focused behavior test when it protects a real
regression. Keep commits ordered and independently reviewable.

By contributing, you agree that your contribution is licensed under the
repository's MIT license.
