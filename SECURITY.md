# Security policy

## Supported versions

Security fixes target the app on the `main` branch.

| Version | Supported |
| --- | --- |
| 2.0.0-alpha.x | Yes |
| 1.0.2 legacy browser build | No; migration support only |
| Earlier versions | No |

The source tree retains Backup and desktop-transition import compatibility.
The legacy browser build receives no security fixes. Migration support covers
moving its data into the app through the
[browser export restore procedure](docs/usage.md#restore-a-browser-era-collection).

## Security boundaries

Notes, snapshots, and exported Backups are local files without
application-level encryption. Preview shows raw HTML as text, runs no
scripts, and loads no remote resources. A web or email link the user clicks
passes to the system handler. See [PRIVACY.md](PRIVACY.md) for the data and
network boundary.

## Reporting a vulnerability

Please report suspected vulnerabilities privately through
[GitHub Security Advisories](https://github.com/astrazds/nota/security/advisories/new).
Include the affected version, impact, reproduction steps, and any suggested
mitigation. Please do not open a public issue for an undisclosed vulnerability.

Include the operating system and the package type. For Linux, include the
desktop environment and whether the session is Wayland or X11. Use a minimal
synthetic Note or export to reproduce the problem. Do not attach your live
collection, private Backups, or corrupt-payload quarantine files to a public
report.
