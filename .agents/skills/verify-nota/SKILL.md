---
name: verify-nota
description: Verify Nota's GPUI window after behavior or visual changes. Use for an isolated launch, keyboard and pointer checks, persistence proof, and screenshots. Route AppImage checks to appimage-rehearsal.
---

# Verify Nota

Launch the `nota` binary and drive that window. Read [the feature index](features/README.md), then the requested feature. Cargo tests in `crates/nota-gui/tests/shell.rs` cover behavior the headless GPUI platform can see. They do not prove rendered type, focus, or spacing.

For packaging or migration checks, use [the AppImage rehearsal](../../../docs/agents/appimage-rehearsal.md).

## Launch

Run from the repository root. Use `mise.toml` and the prerequisites in `CONTRIBUTING.md`.

```bash
mise exec -- cargo build -p nota-gui --locked
nota_profile=$(mktemp -d)
./target/debug/nota --data-dir "$nota_profile"
```

On Windows the binary is `target\debug\nota.exe`. `--data-dir` must be an absolute path. The profile is that directory.

A second launch of the same directory fails on `profile.lock` and exits. Close the first window, or choose another directory.

## What to record

Record the commit, the binary path, the profile path, and each action you took. After a normal close, reopen the same `--data-dir` and compare `collection.json` with what the window showed. Use synthetic Notes. Do not attach a personal collection.

Report a step you could not run. A skipped step is not a pass.
