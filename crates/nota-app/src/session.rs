use std::fs::{File, OpenOptions, TryLockError};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

use chrono::Utc;
use nota_core::backup::{BackupHealthRecord, backup_file_name};
use nota_core::exchange::{
    ExchangeError, ImportDestination, StagedImport, confirm_copy, export_notebook, stage_import,
};
use nota_core::markdown_editing::{
    ByteSelection, FormattingResult, MarkdownCommand, apply_markdown_command,
};
use nota_core::tag_rules::collect_note_tags;
use nota_core::transition::ThemePreference;
use uuid::Uuid;

use nota_core::Note;
use nota_core::note_workspace::FocusIntent;
use nota_core::product::{
    Prompt, clear_deleted_prompt, delete_prompt, permanent_delete_prompt, tag_cleanup_prompt,
};

use crate::app::{AppModel, AppliedImport};
use crate::command::Command;
use crate::frame::{DeletedRow, Frame, FrameNotification, FrameRecovery, FrameRow};
use crate::persistence::PersistenceWorker;
use crate::storage::{
    CollectionEnvelope, LoadOutcome, NativeStore, Preferences, StorageError, write_atomic,
};

#[derive(Debug, Default)]
pub struct SessionOptions {
    pub data_directory: Option<PathBuf>,
}

#[derive(Debug)]
pub struct SessionError {
    pub code: &'static str,
    pub message: String,
}

impl SessionError {
    pub fn new(code: &'static str, message: impl ToString) -> Self {
        Self {
            code,
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for SessionError {}
impl From<StorageError> for SessionError {
    fn from(error: StorageError) -> Self {
        Self::new("storage", error)
    }
}

/// Owns one writable profile. Callers serialize commands and flush before closing.
pub struct Session {
    pub app: AppModel,
    store: NativeStore,
    preferences: Preferences,
    worker: PersistenceWorker,
    completions: Receiver<Result<u64, StorageError>>,
    edit_sequence: u64,
    metadata_pending: bool,
    confirm: Option<Pending>,
    _profile_lock: File,
}

impl Session {
    pub fn open(options: SessionOptions) -> Result<Self, SessionError> {
        Self::open_with_completion(options, || {})
    }

    pub fn open_with_completion(
        options: SessionOptions,
        completed: impl Fn() + Send + 'static,
    ) -> Result<Self, SessionError> {
        let store = match options.data_directory {
            Some(path) if path.is_absolute() => NativeStore::at(path),
            Some(_) => {
                return Err(SessionError::new(
                    "invalid_path",
                    "Data directory must be absolute",
                ));
            }
            None => NativeStore::discover()?,
        };
        std::fs::create_dir_all(store.data_dir()).map_err(|e| SessionError::new("storage", e))?;
        let profile_lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(store.data_dir().join("profile.lock"))
            .map_err(|e| SessionError::new("storage", e))?;
        profile_lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => {
                SessionError::new("profile_in_use", "Nota is already open with this notebook.")
            }
            TryLockError::Error(error) => SessionError::new("profile_in_use", error),
        })?;
        let (app, preferences) = load_profile(&store)?;
        let (sender, completions) = mpsc::channel();
        let worker = PersistenceWorker::start(store.clone(), move |result| {
            if sender.send(result).is_ok() {
                completed();
            }
        });
        Ok(Self {
            app,
            store,
            preferences,
            worker,
            completions,
            edit_sequence: 0,
            metadata_pending: false,
            confirm: None,
            _profile_lock: profile_lock,
        })
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    /// Records the window size in logical pixels. The next `flush` writes it.
    pub fn remember_window_size(&mut self, width: i32, height: i32) {
        self.preferences.window_width = width;
        self.preferences.window_height = height;
    }

    fn schedule_save(&mut self) -> Result<(), SessionError> {
        if self
            .worker
            .schedule(self.app.revision(), self.app.collection())
        {
            Ok(())
        } else {
            self.app
                .note_save_failed("Persistence worker stopped".into());
            Err(SessionError::new("storage", "Persistence worker stopped"))
        }
    }
    pub fn poll(&mut self) {
        while let Ok(result) = self.completions.try_recv() {
            match result {
                Ok(revision) => {
                    if self.metadata_pending
                        && let Err(error) = self.persist_metadata()
                    {
                        self.app.note_save_failed(error.to_string());
                    } else {
                        self.app.note_saved(revision);
                    }
                }
                Err(error) => {
                    self.app.note_save_failed(error.to_string());
                }
            }
        }
    }

    pub fn flush(&mut self) -> Result<(), SessionError> {
        self.poll();
        if self.app.is_in_storage_recovery() {
            return Ok(());
        }
        let result = self.worker.flush().and_then(|revision| {
            self.persist_metadata()?;
            Ok(revision)
        });
        self.poll();
        match result {
            Ok(revision) => {
                self.app.note_saved(revision);
                Ok(())
            }
            Err(error) => {
                self.app.note_save_failed(error.to_string());
                Err(error.into())
            }
        }
    }

    fn persist_metadata(&mut self) -> Result<(), StorageError> {
        self.preferences.theme = self.app.theme;
        self.store.save_preferences(&self.preferences)?;
        self.store
            .persist_backup_health(self.app.backup_health.as_ref())?;
        self.metadata_pending = false;
        Ok(())
    }

    /// Applies one session command.
    pub fn apply(&mut self, command: Command) -> Result<(), SessionError> {
        self.poll();
        if self.app.is_in_storage_recovery() && !allowed_during_recovery(&command) {
            return Err(SessionError::new(
                "storage_recovery",
                "Resolve Storage Recovery before editing",
            ));
        }
        let revision = self.app.revision();
        self.dispatch(command)?;
        if self.app.revision() != revision {
            self.schedule_save()?;
        }
        Ok(())
    }

    /// Formats one selection. `start` and `end` are UTF-8 byte offsets into `content`.
    pub fn format(
        &mut self,
        content: &str,
        start: usize,
        end: usize,
        kind: MarkdownCommand,
    ) -> Result<FormattingResult, SessionError> {
        self.poll();
        let selection = ByteSelection::new(content, start, end)
            .ok_or_else(|| SessionError::new("invalid_selection", "Invalid selection"))?;
        Ok(apply_markdown_command(content, selection, kind))
    }

    pub fn take_focus_title(&mut self) -> bool {
        self.app.workspace.take_focus_intent() == FocusIntent::NoteTitle
    }

    pub fn tag_suggestion_labels(&self, input: &str) -> Vec<String> {
        self.app
            .tag_suggestions(input)
            .into_iter()
            .map(|suggestion| suggestion.completed_input)
            .collect()
    }

    fn dispatch(&mut self, command: Command) -> Result<(), SessionError> {
        match command {
            Command::Snapshot => {}
            Command::NewNote => {
                self.app.quick_capture();
            }
            Command::Resize { width_px } => {
                self.app.resize(width_px);
            }
            Command::SetViewMode { mode } => {
                self.app.set_view_mode(mode);
            }
            Command::SetTheme { theme } => self.store_theme(theme)?,
            Command::ToggleNavigation => {
                self.app.toggle_navigation();
            }
            Command::SelectNote { id } => {
                self.require_note(id, false)?;
                self.app.select_note(id);
            }
            Command::EditNote {
                id,
                edit_sequence,
                title,
                content,
                tags_input,
            } => {
                self.require_note(id, false)?;
                if edit_sequence <= self.edit_sequence {
                    return Err(SessionError::new(
                        "stale_edit",
                        "Edit sequence has already been acknowledged",
                    ));
                }
                let selected = self.app.workspace.selected_id();
                self.app.select_note(id);
                self.app.update_title(title);
                self.app.update_content(content);
                self.app.update_tags(tags_input);
                if let Some(selected) = selected {
                    self.app.select_note(selected);
                }
                self.edit_sequence = edit_sequence;
            }
            Command::Search { query } => {
                self.app.edit_search(query);
                self.app.commit_search();
            }
            Command::FilterTag { tag } => match tag {
                Some(tag) => {
                    self.app.select_tag(tag);
                }
                None => {
                    self.app.clear_tag();
                }
            },
            Command::FilterPinned { pinned } => {
                self.app.set_pinned_filter(pinned);
            }
            Command::TogglePin { id } => {
                self.require_note(id, false)?;
                self.app.toggle_pin(id);
            }
            Command::AskDelete { id } => {
                let title = self.require_note(id, false)?.display_title().to_string();
                self.app.workspace.select_note(id);
                self.confirm = Some(Pending::Delete { id, title });
            }
            Command::AskPermanentDelete { id } => {
                self.require_note(id, true)?;
                self.confirm = Some(Pending::PermanentDelete { id });
            }
            Command::AskClearDeleted => {
                let count = self.app.workspace.recently_deleted_notes().len();
                self.confirm = (count > 0).then_some(Pending::ClearDeleted { count });
            }
            Command::AcceptConfirm => match self.confirm.take() {
                Some(Pending::Delete { id, .. }) => {
                    self.require_note(id, false)?;
                    self.app.delete_note(id);
                }
                Some(Pending::PermanentDelete { id }) => {
                    self.app.permanently_delete(id);
                }
                Some(Pending::ClearDeleted { .. }) => {
                    self.app.clear_recently_deleted();
                }
                Some(Pending::Import(staged)) => self.commit_import(&staged)?,
                None => {
                    return Err(SessionError::new(
                        "no_pending_import",
                        "Choose a backup first",
                    ));
                }
            },
            Command::DismissConfirm => {
                if let Some(Pending::Import(_)) = self.confirm.take() {
                    self.app.cancel_import();
                }
            }
            Command::RestoreNote { id } => {
                self.require_note(id, true)?;
                self.app.restore_recently_deleted(id);
            }
            Command::ImportNotebook { json } => {
                self.confirm = None;
                let destination = ImportDestination {
                    notes: self.app.workspace.notes(),
                    recently_deleted: self.app.workspace.recently_deleted_notes(),
                    storage_recovery: self.app.is_in_storage_recovery(),
                };
                match stage_import(&json, destination) {
                    Ok(staged) => {
                        self.app.announce_backup_ready();
                        self.confirm = Some(Pending::Import(staged));
                    }
                    Err(error) => return Err(exchange_error(error)),
                }
            }
            Command::ExportNotebook { path } => {
                let exported = self.notebook_export()?;
                write_atomic(&path, exported.json.as_bytes())?;
                self.record_successful_notes_export(exported.health)?;
            }
            Command::RestorePrevious => {
                resolve_recovery(&mut self.app, &self.store, false)?;
            }
            Command::StartEmpty => {
                resolve_recovery(&mut self.app, &self.store, true)?;
            }
            Command::ApplyTagCleanup => {
                self.app.apply_tag_cleanup();
            }
            Command::AcceptTagSuggestion { input } => {
                self.app.accept_tag_suggestion(input);
            }
            Command::StartEditTags => {
                self.app.start_edit_tags();
            }
            Command::FinishEditTags => {
                self.app.finish_edit_tags();
            }
            Command::DismissNotification { generation } => {
                self.app.dismiss_notification(generation);
            }
        }
        Ok(())
    }

    fn store_theme(&mut self, theme: ThemePreference) -> Result<(), SessionError> {
        let preferences = Preferences {
            theme,
            ..self.preferences.clone()
        };
        self.store.save_preferences(&preferences)?;
        self.preferences = preferences;
        self.app.theme = theme;
        Ok(())
    }

    fn commit_import(&mut self, staged: &StagedImport) -> Result<(), SessionError> {
        if let Some(recovery) = self.app.storage_recovery() {
            self.store.preserve_corrupt(recovery, Utc::now())?;
        }
        match self
            .app
            .commit_staged_import(staged)
            .map_err(exchange_error)?
        {
            AppliedImport::Merged => {}
            AppliedImport::Replaced => {
                self.metadata_pending = true;
            }
        }
        Ok(())
    }

    pub fn notebook_export(&self) -> Result<nota_core::exchange::NotebookExport, SessionError> {
        export_notebook(
            self.app.workspace.notes(),
            self.app.workspace.recently_deleted_notes(),
            self.app.theme,
            Utc::now(),
        )
        .map_err(|error| SessionError::new("backup", error))
    }

    pub fn record_successful_notes_export(
        &mut self,
        health: BackupHealthRecord,
    ) -> Result<(), SessionError> {
        self.store.save_backup_health(&health)?;
        self.app.backup_exported(health.last_successful_export_at);
        Ok(())
    }

    fn require_note(&self, id: Uuid, deleted: bool) -> Result<&Note, SessionError> {
        let notes = if deleted {
            self.app.workspace.recently_deleted_notes()
        } else {
            self.app.workspace.notes()
        };
        notes.iter().find(|note| note.id == id).ok_or_else(|| {
            SessionError::new("note_not_found", "The requested note no longer exists")
        })
    }

    pub fn frame(&self) -> Frame {
        let rendered = self.app.note_list_render_model();
        let list = self.app.note_list.list_copy(self.app.workspace.notes());
        let rows = rendered
            .projection
            .rows
            .into_iter()
            .map(|row| FrameRow {
                id: row.id,
                title: row.display_title,
                preview: row.preview,
                date: row.display_date,
                is_pinned: row.is_pinned,
            })
            .collect();
        let recently_deleted = self
            .app
            .workspace
            .recently_deleted_notes()
            .iter()
            .map(|note| DeletedRow {
                id: note.id,
                title: note.display_title().to_string(),
            })
            .collect();
        let notification = self
            .app
            .notification
            .as_ref()
            .map(|notification| FrameNotification {
                message: notification.message.clone(),
                tone: notification.tone,
            });
        let health = self.app.backup_health_status(Utc::now()).sentences();
        let confirm = self.confirm.as_ref().map(|pending| match pending {
            Pending::Delete { title, .. } => delete_prompt(title),
            Pending::PermanentDelete { .. } => permanent_delete_prompt(),
            Pending::ClearDeleted { count } => clear_deleted_prompt(*count),
            Pending::Import(staged) => {
                let copy = confirm_copy(staged, Utc::now());
                Prompt {
                    title: copy.title,
                    body: copy.body,
                    action: copy.action,
                }
            }
        });
        let plan = self.app.workspace.tag_cleanup_plan();
        let tag_cleanup = if plan.is_empty() {
            None
        } else {
            let detail = plan
                .changes
                .iter()
                .map(|change| {
                    format!(
                        "{} -> {}",
                        change.before.join(", "),
                        change.after.join(", ")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            Some(tag_cleanup_prompt(detail))
        };
        Frame {
            edit_sequence: self.edit_sequence,
            selected_note: self.app.workspace.selected_note(),
            rows,
            recently_deleted,
            search_input: self.app.note_list.search_input().to_string(),
            active_tag: self.app.note_list.active_tag().map(str::to_string),
            tags: collect_note_tags(self.app.workspace.notes()),
            pinned_only: self.app.note_list.pinned_only(),
            view_mode: self.app.view_mode,
            theme: self.app.theme,
            save_status: self.app.save_status,
            backup_health: health.label,
            backup_detail: health.detail,
            notification,
            recovery: self.app.storage_recovery().map(|recovery| FrameRecovery {
                reason: recovery.reason.clone(),
                can_restore_previous: recovery.previous_snapshot.is_some(),
            }),
            confirm,
            suggested_export_name: backup_file_name(Utc::now()),
            data_directory: self.store.data_dir().to_path_buf(),
            layout: self.app.layout,
            list_title: list.title,
            list_body: list.body,
            drawer_open: self.app.note_list_visible,
            editing_tags: self.app.is_editing_tags(),
            tag_cleanup,
            quarantine: if self.store.has_quarantined_corrupt_payloads() {
                "Corrupt payload quarantined".to_string()
            } else {
                "No corrupt payload quarantine".to_string()
            },
        }
    }
}

/// The one open confirmation and the data it was asked with.
enum Pending {
    Delete { id: Uuid, title: String },
    PermanentDelete { id: Uuid },
    ClearDeleted { count: usize },
    Import(StagedImport),
}

fn allowed_during_recovery(command: &Command) -> bool {
    matches!(
        command,
        Command::Snapshot
            | Command::RestorePrevious
            | Command::StartEmpty
            | Command::ImportNotebook { .. }
            | Command::AcceptConfirm
            | Command::DismissConfirm
            | Command::Resize { .. }
            | Command::DismissNotification { .. }
    )
}

fn load_profile(store: &NativeStore) -> Result<(AppModel, Preferences), StorageError> {
    let (collection, recovery) = match store.load_collection()? {
        LoadOutcome::Ready(collection) => (collection, None),
        LoadOutcome::Recovery(recovery) => (CollectionEnvelope::empty(), Some(recovery)),
    };
    let preferences = store.load_preferences();
    let mut app = AppModel::new(collection, preferences.theme, store.load_backup_health());
    app.set_storage_recovery(recovery);
    Ok((app, preferences))
}

fn resolve_recovery(
    app: &mut AppModel,
    store: &NativeStore,
    empty: bool,
) -> Result<(), StorageError> {
    let state = app
        .storage_recovery()
        .ok_or_else(|| StorageError::InvalidCollection("No recovery is pending".into()))?;
    let collection = if empty {
        store.start_empty(state, Utc::now())?.0
    } else {
        store.restore_previous(state)?
    };
    app.replace_loaded_collection(collection);
    app.set_storage_recovery(None);
    Ok(())
}

fn exchange_error(error: ExchangeError) -> SessionError {
    let code = match &error {
        ExchangeError::RecoveryRefusesCompleteRestore => "storage_recovery",
        ExchangeError::Transition(_) => "invalid_transition",
        ExchangeError::Backup(_)
        | ExchangeError::Unreadable(_)
        | ExchangeError::UnsupportedKind(_) => "invalid_backup",
    };
    SessionError::new(code, error)
}
