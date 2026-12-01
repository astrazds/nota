# Nota verification map

Read this index before you verify a feature. Use the two layers in
[verify-nota](../SKILL.md): the headless tests first, then a live run for what
they cannot see.

## Conventions

- Start a live run on an empty disposable profile and the current build.
  Create synthetic Notes through the interface, or copy the fixture profile
  before launch.
- Each recipe names the headless tests that cover it. They are in
  `crates/nota-gui/tests/shell.rs`.
- For a feature-level claim, cover every listed entry point. Report each skip.
  One passing recipe does not establish whole-app coverage.
- Labels are the visible control names. Shortcuts use `Cmd` on macOS.

## Features

| Feature | Recipe | Observable proof |
| --- | --- | --- |
| Capture and save | [Writing](writing.md) | Title and body survive a restart with the same identity |
| Find and organise | [Search and tags](search.md) | Queries and filters explain the results, and pin state persists |
| Read Markdown | [View modes](view-modes.md) | Write, Preview, and Split show the same Note |
| Recover deletion | [Recently Deleted](deletion.md) | Named confirmation, a distinct recovery section, and restoration |
| Keep recovery copies | [Backup and recovery](backup.md) | Saved file contents, previewed merge, and explicit recovery choices |

## Coverage limits

This map names each path. It does not prove one. Theme and **About Nota** are
further visible controls. Check them when a change touches appearance or
diagnostics. Their tests are `the_theme_choice_restyles_the_window_and_is_stored`
and `about_nota_shows_the_version_and_where_notes_are_stored`.

Labels come from `docs/usage.md`, `CONTEXT.md`, and `crates/nota-gui/src/shell/`.
Update a recipe against the running app when a control changes.
