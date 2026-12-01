# Nota documentation

Start with the guide that matches your task:

| Task | Guide |
| --- | --- |
| Run Nota and understand its current release status | [README](../README.md) |
| See the Light and Dark themes | [Theme screenshot](screenshots.md) |
| Write, search, back up, migrate, or recover Notes | [User guide](usage.md) |
| Set up a development environment, verify a change, or package the app | [Contributing](../CONTRIBUTING.md) |
| Find the owner of a behavior or data contract | [Architecture](architecture.md) |
| Use the product's domain language | [Context](../CONTEXT.md) |
| Understand the product's users and scope | [Product](../PRODUCT.md) |
| Change layout, typography, or controls | [Design system](../DESIGN.md) |
| Prepare screenshots, icons, or external copy | [Brand toolkit](brand-toolkit.md) |
| Use the current logo and platform icon assets | [Focus logo](brand-toolkit.md#application-icon-assets) |
| Find the reason for an architectural choice | [Decision records](adr/README.md) |
| Drive the running app with an isolated profile | [Verification procedure](../.claude/skills/verify/SKILL.md) |
| Understand local storage and network behavior | [Privacy](../PRIVACY.md) |
| Report a vulnerability | [Security](../SECURITY.md) |

Agents start at [AGENTS.md](../AGENTS.md). Agent workflows use [domain guidance](agents/domain.md), the
[GitHub issue tracker](agents/issue-tracker.md), and the
[triage label vocabulary](agents/triage-labels.md).

Current documentation describes the Focus layout in the one GPUI shell and
its Rust workspace. [ADR-0013](adr/0013-gpui-single-frontend.md) records the
move from the GTK and WinUI frontends. Older ADRs keep the browser, GTK, and
WinUI implementations and their rationale as history. Their status notes
point to the current owners. Generated API documentation comes from
`mise run doc` and is not edited by hand.

The dated verification records for the GTK and WinUI frontends were removed
with those frontends. They remain in the Git history.
