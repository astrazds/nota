# AppImage rehearsal

Use this procedure to verify the current AppImage and the migration contracts.
Repeating this procedure does not publish a release or retire a hosted browser
app.

Agents: follow this file when the user runs `/appimage-rehearsal` or asks to
rehearse the AppImage.

## Done when

- `mise run package` produced `dist/Nota-x86_64.AppImage` from the current checkout, with `LINUXDEPLOY` set.
- `mise exec -- cargo test -p nota-core --test transition_compatibility --locked` passed.
- A window titled `Nota` is open from that AppImage.
- The profile is an absolute `--data-dir` created for this run.
- A human restored a desktop-transition JSON into the empty collection, confirmed the Notes, confirmed that importing that file again offers **Import these notes?**, and confirmed that the merge still adds a Note.
- The report names the AppImage path, the profile directory, and each human check. The report does not claim a 2.0.0 release or publication.

If the human is not at the machine, stop after the isolated window is open.

## 1. Build

Download the linuxdeploy tool the CI workflow uses, then package:

```bash
linuxdeploy=$(mktemp)
curl --fail --location --silent --show-error --output "$linuxdeploy" \
  https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
chmod +x "$linuxdeploy"
LINUXDEPLOY="$linuxdeploy" APPIMAGE_EXTRACT_AND_RUN=1 mise run package
```

Done when `dist/Nota-x86_64.AppImage` exists and
`dist/Nota.AppDir/usr/share/applications/net.astrazds.Nota.desktop` contains
`Exec=nota`.

## 2. Verify the automated compatibility path

```bash
mise exec -- cargo test -p nota-core --test transition_compatibility --locked
```

The desktop-transition fixture is
`crates/nota-core/tests/fixtures/desktop-transition-v1.json`.

## 3. Launch with an isolated profile

Create an absolute temporary directory and launch the AppImage with it:

```bash
nota_profile=$(mktemp -d)
./dist/Nota-x86_64.AppImage --data-dir "$nota_profile"
```

Done when the window title is `Nota` and the profile has no `collection.json`
before restore.

## 4. Check migration and Backup import

For a synthetic rehearsal, use the committed desktop-transition fixture.
For a real migration, use a transition export supplied from a legacy browser
build. This source tree no longer produces browser exports.

1. In the AppImage, open **Notes**, then **Backup**, then **Restore from backup**. Select the desktop-transition JSON. Confirm **Restore this backup?**.
2. Confirm the restored Notes, then close and reopen the AppImage with the same `--data-dir` and check that the collection persists. If the file contains Recently Deleted Notes or a Theme preference, confirm those values too.
3. Import the same file again. The dialog must offer **Import these notes?**. Cancel it. The collection must stay unchanged.
4. Import a notes-only Backup that contains a different Note. Confirming the import must add the Note without clearing the restored collection.

If the human is away, leave the isolated window running and print the profile path.

## 5. Report

Report the AppImage path and modification time, the test result, the profile
path, the window title, the process ID, and whether `collection.json` appeared
after restore. Report each human check as done or blocked. Keep local profile
paths and process identifiers in the local receipt. Public PR evidence should
contain synthetic observations and test results without machine-specific paths.

See [the user guide](../usage.md#import-or-restore-a-notebook) for the
Backup and desktop-transition distinction.
