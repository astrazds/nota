#![forbid(unsafe_code)]

mod launch_error;
mod shell;
mod theme;

use futures::channel::mpsc::UnboundedReceiver;
use gpui_kit::component::TitleBar;
use gpui_kit::{
    App, AppContext, Bounds, ClickEvent, Decorations, TitlebarOptions, Window, WindowBounds,
    WindowOptions, px, size,
};
use nota_app::session::Session;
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

/// The title bar Nota draws where the desktop draws none, as GNOME on Wayland does.
/// `None` where the system draws the title bar. `close` runs when its close button
/// is clicked, in place of closing the window.
fn client_title_bar(
    window: &Window,
    close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Option<TitleBar> {
    matches!(window.window_decorations(), Decorations::Client { .. })
        .then(|| TitleBar::new().on_close_window(close))
}

/// Prepares GPUI for Nota. Call once, before the first window opens.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    theme::register_fonts(cx).expect("the bundled fonts are valid");
}

/// Opens the main window, or a window that says why Nota could not open. Returns
/// whether the main window opened. Nota quits when its last window closes.
pub fn open(opened: Result<(Session, UnboundedReceiver<()>), String>, cx: &mut App) -> bool {
    // Nota installs no HTTP client. Preview therefore cannot fetch a remote image.
    init(cx);
    cx.on_window_closed(|cx, _| cx.quit()).detach();
    let failure = match opened {
        Ok((session, saved)) => {
            let options = window_options(session.preferences(), cx);
            let opened = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Shell::new(session, saved, window, cx))
            });
            match opened {
                Ok(_) => return true,
                Err(error) => format!("Nota could not open its window. {error}"),
            }
        }
        Err(message) => message,
    };
    if let Err(error) = launch_error::open(failure.clone(), cx) {
        eprintln!("nota: {failure} ({error})");
        cx.quit();
    }
    false
}
