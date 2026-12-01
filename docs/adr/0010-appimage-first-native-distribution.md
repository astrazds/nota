# AppImage as the first native distribution artifact

Status: Active for the Linux AppImage. `crates/xtask` builds `dist/Nota-x86_64.AppImage` when `LINUXDEPLOY` is set. The image does not bundle a toolkit runtime. The Meson and WebKit sentences below record the original plan. Repeat [the AppImage rehearsal](../agents/appimage-rehearsal.md) for packaging or migration changes. Stable release and publication remain separate.

This decision covers Linux. Windows and macOS packages are described in [ADR-0013](0013-gpui-single-frontend.md).

See [the decision index](README.md) and [current architecture](../architecture.md).

ADR-0009 originally packaged native Nota with Meson plus a GNOME 50 Flatpak, and withheld 2.0.0 until Flatpak build/install/run. Flatpak tooling is not the first local gate, and the first shippable artifact needs to be something this repository can actually build and run. Native Nota wraps the existing Meson prefix in an x86_64 AppImage (GTK4 plus bundled WebKitGTK 6 helpers) as the first distribution path. `cargo run -p nota-desktop` stays the development path. The Devel Flatpak manifest remains in tree for later and is not retired. 2.0.0 stays a prerelease until that AppImage runs a clean-profile web-to-desktop rehearsal.

`build-aux/package_appimage.py` is the packager: it copies WebKit helpers into the AppDir, writes a runtime hook for bundled fonts and a `bwrap` overlay of `/usr/lib/webkitgtk-6.0` (this distro's WebKitGTK 6 ignores `WEBKIT_EXEC_PATH`), and invokes linuxdeploy. linuxdeploy writes into `dist/`; the packager keeps the newly produced AppImage rather than an older `*.AppImage` already in that directory. AppDir contract tests live beside the packager. The clean-profile web-to-desktop rehearsal procedure is `docs/agents/appimage-rehearsal.md`.

This amends the ADR-0009 packaging gate only. Browser hosting retirement, tagging, and publication remain separate approvals.
