# Privacy

Effective date: 2026-10-06

Nota is a local-first Markdown note app for Windows, Linux, and macOS. It
stores Notes on the device. This policy also covers legacy browser builds.

## Data collection

Nota does not collect, sell, transmit, or remotely store personal information,
note content, titles, Tags, Backup files, analytics events, or crash reports.

There is no account, no backend, and no sync service.

## Where Notes live

Nota writes a versioned `collection.json` in one directory:

- Windows: `%LOCALAPPDATA%\net.astrazds.Nota`
- Linux: `$XDG_DATA_HOME/net.astrazds.Nota`, typically
  `~/.local/share/net.astrazds.Nota`
- macOS: `~/Library/Application Support/net.astrazds.Nota`

Preferences, Backup Health, a previous valid snapshot, and any corrupt-payload
quarantine files share that directory. These are local JSON files. Nota does
not encrypt them or exported Backups. A `--data-dir` argument selects a
different local directory. A local `profile.lock` prevents two writers.

Nota has no web view and keeps no browser cache.

Legacy browser builds store Notes in LocalStorage under `nota-*` keys in that
browser profile, with a fallback read of legacy `noter-*` keys.

## Backup and export

**Save backup** writes a JSON file the user chooses. The file contains active
Notes, Recently Deleted, Theme, and Backup Health. **Restore from backup**
reads a file the user chose. A complete file replaces the notebook only when
that notebook is empty. Older notes-only Backup files still merge. Browser-era
desktop-transition files remain compatible.

Nota does not upload those files. If you copy, email, or otherwise share an
exported Backup, that sharing is controlled by you and by the destination you
choose.

## Network

Nota does not require network access to create, edit, search, preview,
delete, restore, or back up Notes. The app contains no HTTP client and makes
no network request of its own. A hosted legacy browser build uses the network
to load its static app files, and its Note operations stay in the browser.

Preview shows raw HTML as text and does not load remote images. When you
click an HTTP, HTTPS, or email link, Nota passes it to the system handler.
The browser or email application then handles that link and may make network
requests.

Building and packaging Nota can download dependencies and the linuxdeploy
tool. These development operations are separate from the app's local Note
workflow.

## Contact

For privacy or support questions, use the repository issue tracker:

[GitHub issues](https://github.com/astrazds/nota/issues).

Use synthetic examples in public reports. Keep Note content, Backups, and
quarantined payloads private. Report suspected vulnerabilities through the
[security reporting process](SECURITY.md#reporting-a-vulnerability).
