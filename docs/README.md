# Nota documentation

Start with the guide that matches your task:

| Task | Guide |
| --- | --- |
| Run Nota and understand its current release status | [README](../README.md) |
| See the 6 October 2026 theme screenshot | [Theme screenshot](screenshots.md) |
| Run or package the Windows app | [Windows guide](windows.md) |
| Read the 30 September 2026 WinUI verification record | [Windows verification record](windows-verification.md) |
| Write, search, back up, migrate, or recover Notes | [User guide](usage.md) |
| Set up a development environment or verify a change | [Contributing](../CONTRIBUTING.md) |
| Find the owner of a behavior or data contract | [Architecture](architecture.md) |
| Use the product's domain language | [Context](../CONTEXT.md) |
| Understand the product's users and scope | [Product](../PRODUCT.md) |
| Change native layout, typography, or controls | [Design system](../DESIGN.md) |
| Prepare screenshots, icons, or external copy | [Brand toolkit](brand-toolkit.md) |
| Use the current logo and platform icon assets | [Focus logo](brand-toolkit.md#application-icon-assets) |
| Find the reason for an architectural choice | [Decision records](adr/README.md) |
| Check the Linux AppImage and migration compatibility | [AppImage rehearsal](agents/appimage-rehearsal.md) |
| Launch an isolated window | [Verification procedure](../.agents/skills/verify-nota/SKILL.md) |
| Read the 11 September 2026 GTK writing record | [Writing verification record](agents/verification-evidence.md) |
| Read the 14 September 2026 GTK Recently Deleted record | [Recently Deleted verification record](recently-deleted-verification.md) |
| Understand local storage and network behavior | [Privacy](../PRIVACY.md) |
| Report a vulnerability | [Security](../SECURITY.md) |

Agent workflows use [domain guidance](agents/domain.md), the
[GitHub issue tracker](agents/issue-tracker.md), and the
[triage label vocabulary](agents/triage-labels.md).

Current documentation describes the GPUI shell and the shared Rust workspace.
Older ADRs retain earlier frontends and their rationale as history. Their
status notes point to the current owners. Generated API documentation comes
from `mise run doc` and is not edited by hand.

The dated writing, Recently Deleted, and Windows records describe runs of the
removed GTK and WinUI apps. They are evidence for those runs. They are not
current procedures.
