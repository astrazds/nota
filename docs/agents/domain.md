# Domain documentation for agents

The shared rule table is [rules.md](rules.md).

Read [CONTEXT.md](../../CONTEXT.md) before changing domain behavior. Use its
terms for Notes, Tags, Backup, Desktop Transition, and Storage Recovery.

Read additional guidance when the task reaches that area:

- [Architecture](../architecture.md) maps behavior to the crate that owns it.
- [Product](../../PRODUCT.md) defines users and product scope.
- [Design](../../DESIGN.md) identifies the styling and layout owners.
- [Brand toolkit](../brand-toolkit.md) covers icons, screenshots, and public copy.
- [ADR index](../adr/README.md) distinguishes active decisions from historical
  browser, GTK, and WinUI implementation notes.
- [Contributing](../../CONTRIBUTING.md) defines development and verification
  commands through `mise.toml`.

This repository has one domain context. `nota-core` owns toolkit-independent
behavior and compatibility formats. `nota-app` owns application state,
persistence, recovery, and the command inventory. `nota-gui` owns the GPUI
shell: the window, widgets, input, focus, file dialogs, theme, and fonts. The
browser, GTK, and WinUI frontends are no longer in tree.

The current Focus layout opens saved Notes in Preview, creates Notes in Write,
and keeps navigation in an on-demand Notes drawer. Follow the current
[architecture guide](../architecture.md#focus-layout-ownership) and
[design system](../../DESIGN.md) when changing these controls. Older ADRs
preserve the earlier layouts.

When a task exposes missing or ambiguous terminology, record the question and
resolve it in the existing domain document. When a decision changes, add or
amend an ADR with its rationale and link the superseded decision. Preserve the
original context rather than silently rewriting it as if the new decision had
always applied.

See [the documentation index](../README.md) for user and agent entrypoints.
