#![forbid(unsafe_code)]

pub mod app;
pub mod command;
pub mod frame;
pub mod persistence;
pub mod preview;
pub mod session;
pub mod storage;

pub use frame::Frame;
pub use nota_core::Note;
pub use nota_core::editor_view::EditorViewMode;
pub use nota_core::layout::Axis;
pub use nota_core::markdown_editing::{MARKDOWN_CHEATSHEET_SECTIONS, MarkdownCommand};
pub use nota_core::markdown_preview::preview_markdown;
pub use nota_core::transition::ThemePreference;

pub const APPLICATION_ID: &str = "net.astrazds.Nota";
