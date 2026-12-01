# Product, repository, and identifiers are Nota

Status: Active. The binary is `nota`. The application id `net.astrazds.Nota` is used on Linux, Windows, and macOS. **Save backup** writes kind `nota.desktop_transition`. Browser LocalStorage references below describe legacy builds. Current native imports preserve the stated legacy format identifiers.

See [the decision index](README.md) and [current architecture](../architecture.md).

The product is **Nota**, and the repository is `astrazds/nota` after leaving the Leptos-era `noter-leptos-md` slug. User-facing copy, desktop `Name`, metainfo, AppImage filename, crates, CSS prefixes, LocalStorage keys, and the `nota-desktop` binary use Nota.

The Linux application ID is `net.astrazds.Nota`. Native collection data lives at `$XDG_DATA_HOME/net.astrazds.Nota`. On first launch, if that directory is absent, the store renames `$XDG_DATA_HOME/net.astrazds.Noter` or a still-older `$XDG_DATA_HOME/noter` directory into the canonical path.

Backup / Export writes kind `nota.desktop_transition` and suggests the filename `nota-backup-YYYY-MM-DD.json`. Import still accepts `noter.flat_collection`. New desktop-transition exports use `nota.desktop_transition`; import still accepts `noter.desktop_transition`. Browser LocalStorage reads `nota-*` keys and falls back to `noter-*` keys.

This supersedes ADR-0009's application ID `net.astrazds.Noter` for new installs while preserving that path as a one-time migration source.
