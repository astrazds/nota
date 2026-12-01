# Nota verification map

Read this index before driving a feature. Launch the app with the procedure in [verify-nota](../SKILL.md). Current labels come from [the user guide](../../../../docs/usage.md) and `crates/nota-gui/src/shell/`.

## Preconditions

- Start with an empty disposable profile and the current build.
- Create synthetic Notes through the window.
- For a feature-level claim, cover every listed entry point. Report skips individually.

## Features

| Feature | Recipe | Observable proof |
| --- | --- | --- |
| Capture and save | [Writing](writing.md) | Title and body survive a restart with the same identity. The footer shows `saved`. |
| Find and organise | [Search and tags](search.md) | Queries and Tag filters change the list. Pin state persists. |
| Read Markdown | [View modes](view-modes.md) | Write, Preview, and Split show the same Note. |
| Recover deletion | [Recently Deleted](deletion.md) | Named confirmation, a distinct recovery section, and restoration. |
| Keep recovery copies | [Backup and recovery](backup.md) | Export contents, a confirmed merge, and explicit recovery decisions. |

## Coverage limits

Theme and **About Nota** are additional controls. Check them when a change touches appearance or diagnostics. AppImage packaging and migration acceptance belong to [the AppImage rehearsal](../../../../docs/agents/appimage-rehearsal.md).
