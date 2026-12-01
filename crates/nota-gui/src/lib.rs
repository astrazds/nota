#![forbid(unsafe_code)]

mod shell;
mod theme;

pub use shell::{Shell, open_session};
pub use theme::Icons;

/// Prepares GPUI for Nota. Call once, before the first window opens.
pub fn init(cx: &mut gpui_kit::App) {
    gpui_kit::init(cx);
    theme::register_fonts(cx).expect("the bundled fonts are valid");
}
