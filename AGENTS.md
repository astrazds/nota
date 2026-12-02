# Nota agent guide

Nota is a local-first Markdown note app. One GPUI shell runs on Windows,
Linux, and macOS over a Rust workspace. This file routes an agent to the
guide that owns each rule. It does not restate them.

## Read before you change behavior

- [CONTEXT.md](CONTEXT.md) defines the domain terms. Use them in code, tests,
  and copy.
- [docs/agents/domain.md](docs/agents/domain.md) names the guide for each
  area, and [docs/architecture.md](docs/architecture.md) names the crate that
  owns each behavior.
- [CONTRIBUTING.md](CONTRIBUTING.md#preserve-the-product-and-data-contracts)
  lists the product and data contracts a change must keep.

## Commands

Run every tool through [mise](mise.toml).

| Command | Use |
| --- | --- |
| `mise run verify` | Format check, Clippy with `-D warnings`, and every test. CI runs the same task. |
| `mise run dev` | Start Nota on the normal data directory. |
| `mise run package` | Build and package the release app under `dist/`. |

## Prove a change

`mise run verify` must pass. For an interface change, add a headless test in
`crates/nota-gui/tests/shell.rs`, then drive the real app with the
[verify skill](.claude/skills/verify/SKILL.md). Start every live run with
`--data-dir` on a new empty directory. Never run against the user's notebook.

Report what you ran and what you saw. Report each check you skipped.

## Commits, pull requests, and issues

- [docs/agents/rules.md](docs/agents/rules.md) lists the commit and pull
  request rules that CI enforces.
- Open a pull request ready for review. Do not merge your own pull request,
  force-push, or rewrite pushed history.
- [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md) gives the
  `gh` commands for issues, and
  [docs/agents/triage-labels.md](docs/agents/triage-labels.md) gives the labels.
- A correctness or data-loss defect you find and do not fix gets an issue.

## Working files

Keep decision trails under `.audit/` and scratch files under `.scratch/`.
Both are ignored. Put evidence a reviewer needs in the pull request.
