# Theme screenshot

This image shows a Windows capture from 6 October 2026, with Light Theme on
the left and Dark Theme on the right. It combines equal halves of two captures
of the same note and view. That build applied one theme to the whole window.

The capture is from the WinUI app that [ADR-0013](adr/0013-gpui-single-frontend.md)
later replaced. It does not show the current GPUI window.

![Nota on Windows, with Light Theme on the left and Dark Theme on the right](assets/readme/nota-themes.png)

## Capture details

The captures used an isolated profile and synthetic notes on Windows 11.
The app version in the capture is `2.0.0-alpha.1`. Theme changes used the
visible app controls.

The source captures and the composite are lossless PNG files at 1662 × 1191
pixels. The composite joins the left half of the Light capture to the right
half of the Dark capture without resizing either image.

Earlier images in the dated [Windows](windows-verification.md),
[writing](agents/verification-evidence.md), and
[Recently Deleted](recently-deleted-verification.md) records are historical
evidence from the removed apps.

To replace this image, follow the
[isolated profile procedure](windows.md#keep-verification-separate-from-personal-notes)
on a current build. Use synthetic notes, the same note, the same view, the
same window size, and the same scroll position in each theme. Save each
capture as PNG. Do not save a resized preview or convert it to JPEG.
Combine equal halves of the captures without resizing.
Inspect the saved image for sharp text, clipped content, open menus, and
accidental personal data.
