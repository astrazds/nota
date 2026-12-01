use std::path::PathBuf;

use nota_core::editor_view::EditorViewMode;
use nota_core::markdown_editing::MarkdownCommand;
use nota_core::transition::ThemePreference;
use uuid::Uuid;

use crate::frame::Frame;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatEdit {
    pub content: String,
    pub caret_byte: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Frame(Box<Frame>),
    Edit(FormatEdit),
    External(Option<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Snapshot,
    NewNote,
    Flush,
    Resize {
        width_px: f64,
    },
    SetViewMode {
        mode: EditorViewMode,
    },
    SetTheme {
        theme: ThemePreference,
    },
    ToggleTheme,
    ToggleNavigation,
    SelectNote {
        id: Uuid,
    },
    EditNote {
        id: Uuid,
        edit_sequence: u64,
        title: String,
        content: String,
        tags_input: String,
    },
    Search {
        query: String,
    },
    FilterTag {
        tag: Option<String>,
    },
    FilterPinned {
        pinned: bool,
    },
    TogglePin {
        id: Uuid,
    },
    AskDelete {
        id: Uuid,
    },
    AskPermanentDelete {
        id: Uuid,
    },
    AskClearDeleted,
    AcceptConfirm,
    DismissConfirm,
    RestoreNote {
        id: Uuid,
    },
    ImportNotebook {
        json: String,
    },
    ExportNotebook {
        path: PathBuf,
    },
    RestorePrevious,
    StartEmpty,
    /// `start` and `end` are UTF-8 byte offsets into `content`.
    Format {
        content: String,
        start: usize,
        end: usize,
        kind: MarkdownCommand,
    },
    ExternalNavigation {
        uri: String,
        user_activated: bool,
    },
    ApplyTagCleanup,
    AcceptTagSuggestion {
        input: String,
    },
    StartEditTags,
    FinishEditTags,
    DismissNotification {
        generation: u64,
    },
}
