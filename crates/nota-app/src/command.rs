use std::path::PathBuf;

use nota_core::editor_view::EditorViewMode;
use nota_core::transition::ThemePreference;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Snapshot,
    NewNote,
    Resize {
        width_px: f64,
    },
    SetViewMode {
        mode: EditorViewMode,
    },
    SetTheme {
        theme: ThemePreference,
    },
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
