# Theme screenshot

This image shows Nota on Windows on 2 December 2026, with Light Theme on the
left and Dark Theme on the right. It combines equal halves of two captures of
the same Note and view. Nota applies one theme to the whole window.

![Nota on Windows, with Light Theme on the left and Dark Theme on the right](assets/readme/nota-themes.png)

## Capture details

The captures use the GPUI app on Windows 11, built from source at version
`2.0.0-alpha.1`, with an isolated profile and synthetic Notes. Each run set
Theme in the profile's `preferences.json` before launch. The top bar in this
capture shows the word Nota between **New note** and **Settings**. That word
was removed from the top bar on 4 December 2026.

Each capture is the window's client area, without the title bar, at
1770 × 1140 pixels. That is a 1180 × 760 window at 150% display scaling. The
composite joins the left half of the Light capture to the right half of the
Dark capture without resizing either image, and it is a lossless PNG.

This image records the app's appearance on Windows. It does not verify Note
entry, and it does not show the Linux or macOS window.

To refresh the image, start the app with `--data-dir` on a private profile, as
[Contributing](../CONTRIBUTING.md#use-an-isolated-profile) describes.

- Use a current build and synthetic Notes.
- Capture the same Note, view, window size, and scroll position in each theme.
- Save each capture as PNG. Do not resize it or convert it to JPEG.
- Join equal halves without resizing.
- Inspect the saved image for sharp text, clipped content, open panels, and
  accidental personal data.
