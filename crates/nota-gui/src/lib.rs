#![forbid(unsafe_code)]

mod shell;
mod theme;

use gpui_kit::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use nota_app::storage::Preferences;

pub use shell::{Shell, open_session};
pub use theme::Icons;

/// The smallest window Nota opens, in logical pixels. A stored size below it is raised.
const MINIMUM_WINDOW: (f32, f32) = (360., 400.);

/// The window Nota opens: centered, at the size the profile remembers.
pub fn window_options(preferences: &Preferences, cx: &App) -> WindowOptions {
    let stored = (preferences.window_width, preferences.window_height);
    let size = size(
        px((stored.0 as f32).max(MINIMUM_WINDOW.0)),
        px((stored.1 as f32).max(MINIMUM_WINDOW.1)),
    );
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(TitlebarOptions {
            title: Some("Nota".into()),
            ..Default::default()
        }),
        app_id: Some(nota_app::APPLICATION_ID.into()),
        ..Default::default()
    }
}

/// Prepares GPUI for Nota. Call once, before the first window opens.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    theme::register_fonts(cx).expect("the bundled fonts are valid");
}
