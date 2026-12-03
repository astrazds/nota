use nota_app::app::{NotificationTone, SaveStatus};
use nota_app::command::Command;
use nota_app::frame::Frame;
use nota_app::session::{Session, SessionOptions};
use nota_app::storage::{CollectionEnvelope, NativeStore};
use nota_app::{Axis, EditorViewMode, MarkdownCommand};
use nota_core::Note;
use nota_core::backup::export_flat_collection_backup;
use serde_json::Value;
use uuid::Uuid;

fn open(path: &std::path::Path) -> Session {
    Session::open(SessionOptions {
        data_directory: Some(path.to_path_buf()),
    })
    .unwrap()
}

fn command(session: &mut Session, command: Command) -> Frame {
    session.apply(command).unwrap();
    session.frame()
}

fn new_note(session: &mut Session) -> Uuid {
    session.apply(Command::NewNote).unwrap();
    session.frame().selected_note.unwrap().id
}

fn edit(id: Uuid, edit_sequence: u64, title: &str, content: &str, tags_input: &str) -> Command {
    Command::EditNote {
        id,
        edit_sequence,
        title: title.into(),
        content: content.into(),
        tags_input: tags_input.into(),
    }
}

#[test]
fn split_stacks_the_editor_above_preview_at_compact_width() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    command(&mut session, Command::Resize { width_px: 560.0 });
    command(
        &mut session,
        Command::SetViewMode {
            mode: EditorViewMode::Split,
        },
    );
    let stacked = session.frame().layout;
    assert_eq!(stacked.axis, Axis::Vertical);
    assert_eq!(stacked.editor_min_height_px, 340.0);
    assert_eq!(stacked.preview_min_height_px, 500.0);
}

#[test]
fn new_note_clears_search_tag_and_pinned_filters_so_the_note_is_visible() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let existing = new_note(&mut session);
    command(&mut session, edit(existing, 1, "Release plan", "", "Work"));
    command(&mut session, Command::TogglePin { id: existing });
    command(
        &mut session,
        Command::Search {
            query: "title:release".into(),
        },
    );
    command(
        &mut session,
        Command::FilterTag {
            tag: Some("Work".into()),
        },
    );
    let filtered = command(&mut session, Command::FilterPinned { pinned: true });
    assert_eq!(filtered.rows.len(), 1);
    let created = command(&mut session, Command::NewNote);
    let new_id = created.selected_note.as_ref().unwrap().id;
    assert_ne!(new_id, existing);
    assert_eq!(created.rows.len(), 2);
    assert!(created.rows.iter().any(|row| row.id == new_id));
    assert_eq!(created.search_input, "");
    assert_eq!(created.active_tag, None);
    assert!(!created.pinned_only);
    assert_eq!(created.view_mode, EditorViewMode::Write);
}

#[test]
fn pinned_filter_changes_visible_rows_without_changing_selection_search_or_revision() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let first = new_note(&mut session);
    command(&mut session, edit(first, 1, "Release plan", "", "Work"));
    command(&mut session, Command::TogglePin { id: first });
    let second = new_note(&mut session);
    command(
        &mut session,
        edit(second, 2, "Release checklist", "", "Work"),
    );
    command(
        &mut session,
        Command::Search {
            query: "title:release".into(),
        },
    );
    let before = command(
        &mut session,
        Command::FilterTag {
            tag: Some("Work".into()),
        },
    );
    assert_eq!(before.rows.len(), 2);
    let revision = session.app.revision();
    let filtered = command(&mut session, Command::FilterPinned { pinned: true });
    assert!(filtered.pinned_only);
    assert_eq!(filtered.rows.len(), 1);
    assert_eq!(filtered.rows[0].id, first);
    assert_eq!(filtered.selected_note.as_ref().unwrap().id, second);
    assert_eq!(filtered.search_input, "title:release");
    assert_eq!(filtered.active_tag.as_deref(), Some("Work"));
    assert_eq!(session.app.revision(), revision);
    let all = command(&mut session, Command::FilterPinned { pinned: false });
    assert!(!all.pinned_only);
    assert_eq!(all.rows.len(), 2);
}

#[test]
fn edits_follow_the_note_identity_and_reopen_with_unicode_and_tags() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let first = new_note(&mut session);
    let second = new_note(&mut session);
    let edited = command(
        &mut session,
        edit(first, 2, "日本語 📝", "café\n😀", "Work, Rust"),
    );
    assert_eq!(edited.selected_note.unwrap().id, second);
    assert_eq!(edited.edit_sequence, 2);
    assert_eq!(
        session
            .apply(edit(first, 1, "stale", "lost", ""))
            .unwrap_err()
            .code,
        "stale_edit"
    );
    session.flush().unwrap();
    drop(session);
    let mut reopened = open(temp.path());
    let selected = command(&mut reopened, Command::SelectNote { id: first });
    assert_eq!(selected.selected_note.as_ref().unwrap().title, "日本語 📝");
    assert_eq!(selected.selected_note.as_ref().unwrap().content, "café\n😀");
    assert_eq!(selected.selected_note.unwrap().tags, ["Work", "Rust"]);
}

#[test]
fn formatting_uses_byte_offsets_and_rejects_a_split_character() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let result = session
        .format("a😀é中z", 1, 10, MarkdownCommand::Bold)
        .unwrap();
    assert_eq!(result.replaced, 1..10);
    assert_eq!(result.replacement, "**😀é中**");
    assert_eq!(result.selection, 14..14);
    assert_eq!(
        session
            .format("😀", 1, 2, MarkdownCommand::Italic)
            .unwrap_err()
            .code,
        "invalid_selection"
    );
    assert!(session.app.workspace.notes().is_empty());
}

#[test]
fn failed_flush_keeps_pending_edits_and_same_session_can_retry() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let id = new_note(&mut session);
    command(&mut session, edit(id, 1, "Must survive", "latest text", ""));
    let collection_path = temp.path().join("collection.json");
    std::fs::create_dir(&collection_path).unwrap();
    assert!(session.flush().is_err());
    assert_eq!(session.frame().save_status, SaveStatus::Failed);
    std::fs::remove_dir(&collection_path).unwrap();
    session.flush().unwrap();
    assert_eq!(session.frame().save_status, SaveStatus::Saved);
    drop(session);
    let reopened = open(temp.path());
    assert_eq!(reopened.app.workspace.notes()[0].title, "Must survive");
    assert_eq!(reopened.app.workspace.notes()[0].content, "latest text");
}

#[test]
fn recovery_gates_mutations_and_preserves_corrupt_bytes_when_restoring_previous() {
    let temp = tempfile::tempdir().unwrap();
    let store = NativeStore::at(temp.path());
    let previous =
        CollectionEnvelope::new(vec![Note::new("Previous".into(), "safe".into())], vec![]);
    store.save_collection(&previous).unwrap();
    store.save_collection(&CollectionEnvelope::empty()).unwrap();
    std::fs::write(temp.path().join("collection.json"), b"{broken").unwrap();
    let mut session = open(temp.path());
    assert_eq!(
        session.apply(Command::NewNote).unwrap_err().code,
        "storage_recovery"
    );
    let during = temp.path().join("during-recovery.json");
    assert_eq!(
        session
            .apply(Command::ExportNotebook {
                path: during.clone(),
            })
            .unwrap_err()
            .code,
        "storage_recovery"
    );
    assert!(session.frame().recovery.unwrap().can_restore_previous);
    command(&mut session, Command::RestorePrevious);
    assert!(session.frame().recovery.is_none());
    assert_eq!(session.app.collection(), previous);
    let preserved = std::fs::read_dir(temp.path())
        .unwrap()
        .filter_map(Result::ok)
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("collection.corrupt-")
        })
        .unwrap();
    assert_eq!(std::fs::read(preserved.path()).unwrap(), b"{broken");
}

#[test]
fn asking_to_delete_another_note_keeps_the_selection_and_drawer_and_names_it() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let first = new_note(&mut session);
    command(&mut session, edit(first, 1, "First", "", ""));
    let second = new_note(&mut session);
    command(&mut session, edit(second, 2, "Second", "", ""));
    command(&mut session, Command::ToggleNavigation);
    assert!(session.frame().drawer_open);

    let asked = command(&mut session, Command::AskDelete { id: first });

    assert_eq!(asked.selected_note.unwrap().id, second);
    assert!(asked.drawer_open);
    let prompt = asked.confirm.unwrap();
    assert_eq!(prompt.title, "Move to Recently Deleted?");
    assert!(prompt.body.contains("First"), "{}", prompt.body);
    assert!(session.app.workspace.recently_deleted_notes().is_empty());

    let dismissed = command(&mut session, Command::DismissConfirm);
    assert!(dismissed.confirm.is_none());
    assert_eq!(dismissed.selected_note.unwrap().id, second);
    assert_eq!(session.app.workspace.notes().len(), 2);
    assert!(session.apply(Command::AcceptConfirm).is_err());

    command(&mut session, Command::AskDelete { id: first });
    let accepted = command(&mut session, Command::AcceptConfirm);
    assert!(accepted.confirm.is_none());
    assert!(accepted.drawer_open);
    assert_eq!(accepted.selected_note.unwrap().id, second);
    assert_eq!(accepted.recently_deleted.len(), 1);
}

#[test]
fn accepting_a_delete_removes_the_note_that_was_asked_about_not_the_later_selection() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let first = new_note(&mut session);
    command(&mut session, edit(first, 1, "First", "", ""));
    let second = new_note(&mut session);
    command(&mut session, edit(second, 2, "Second", "", ""));

    command(&mut session, Command::AskDelete { id: first });
    command(&mut session, Command::SelectNote { id: second });
    let accepted = command(&mut session, Command::AcceptConfirm);

    assert_eq!(accepted.recently_deleted.len(), 1);
    assert_eq!(accepted.recently_deleted[0].id, first);
    assert_eq!(accepted.selected_note.unwrap().id, second);
}

#[test]
fn clear_deleted_prompt_is_absent_when_nothing_is_deleted_and_counts_when_asked() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    assert!(
        command(&mut session, Command::AskClearDeleted)
            .confirm
            .is_none()
    );
    let note = new_note(&mut session);
    command(&mut session, Command::AskDelete { id: note });
    command(&mut session, Command::AcceptConfirm);

    let asked = command(&mut session, Command::AskClearDeleted);
    assert!(
        asked
            .confirm
            .unwrap()
            .body
            .contains("1 recently deleted Note")
    );
    command(&mut session, Command::DismissConfirm);
    assert_eq!(session.app.workspace.recently_deleted_notes().len(), 1);

    command(&mut session, Command::AskClearDeleted);
    command(&mut session, Command::AcceptConfirm);
    assert!(session.app.workspace.recently_deleted_notes().is_empty());
}

#[test]
fn merge_import_previews_counts_then_replaces_identity_and_adds_new_note() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    command(&mut session, Command::NewNote);
    let mut replacement = session.app.workspace.notes()[0].clone();
    replacement.title = "Replacement".into();
    let extra = Note::new("Extra".into(), "body".into());
    let backup = export_flat_collection_backup(&[replacement.clone(), extra]).unwrap();
    let preview = command(
        &mut session,
        Command::ImportNotebook {
            json: backup.clone(),
        },
    );
    let pending = preview.confirm.unwrap();
    assert_eq!(pending.title, "Import these notes?");
    assert_eq!(pending.action, "Import");
    assert_eq!(
        pending.body,
        "Notes in this file: 2\n\nNotes to add: 1\nNotes to replace: 1"
    );
    assert_ne!(session.app.workspace.notes()[0].title, "Replacement");
    command(&mut session, Command::AcceptConfirm);
    session.flush().unwrap();
    assert_eq!(session.app.workspace.notes().len(), 2);
    assert!(session.app.workspace.notes().contains(&replacement));
    assert!(session.frame().confirm.is_none());
}

#[test]
fn staging_an_import_says_backup_ready_and_dismissing_it_says_cancelled() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    let backup =
        export_flat_collection_backup(&[Note::new("Ïmported".into(), "body".into())]).unwrap();
    let notice = |frame: Frame| {
        frame
            .notification
            .map(|notification| (notification.message, notification.tone))
    };

    let staged = command(&mut session, Command::ImportNotebook { json: backup });
    assert!(staged.confirm.is_some());
    assert_eq!(
        notice(staged),
        Some(("Backup ready".to_string(), NotificationTone::Success))
    );

    let dismissed = command(&mut session, Command::DismissConfirm);
    assert!(dismissed.confirm.is_none());
    assert_eq!(
        notice(dismissed),
        Some((
            "Backup import cancelled".to_string(),
            NotificationTone::Progress
        ))
    );
    assert!(session.app.workspace.notes().is_empty());
}

#[test]
fn complete_notebook_restores_an_empty_profile_and_merges_active_notes_otherwise() {
    use nota_core::transition::{ThemePreference, export_desktop_transition};
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    command(&mut session, Command::NewNote);
    command(
        &mut session,
        Command::SetTheme {
            theme: ThemePreference::Light,
        },
    );
    let active = session.app.workspace.notes()[0].clone();
    let deleted = Note::new("Deleted".into(), "trash".into());
    let notebook = export_desktop_transition(
        std::slice::from_ref(&active),
        std::slice::from_ref(&deleted),
        ThemePreference::Dark,
        None,
    )
    .unwrap();
    let staged = command(
        &mut session,
        Command::ImportNotebook {
            json: notebook.clone(),
        },
    );
    assert_eq!(staged.confirm.as_ref().unwrap().action, "Import");
    assert!(staged.confirm.unwrap().body.contains("are not applied"));
    command(&mut session, Command::AcceptConfirm);
    assert_eq!(session.app.theme, ThemePreference::Light);
    assert!(session.app.workspace.recently_deleted_notes().is_empty());
    assert_eq!(session.app.workspace.notes().len(), 1);

    let empty_dir = temp.path().join("empty");
    std::fs::create_dir(&empty_dir).unwrap();
    let mut empty = open(&empty_dir);
    let staged = command(
        &mut empty,
        Command::ImportNotebook {
            json: notebook.clone(),
        },
    );
    assert_eq!(staged.confirm.as_ref().unwrap().action, "Restore");
    command(&mut empty, Command::AcceptConfirm);
    assert_eq!(empty.app.theme, ThemePreference::Dark);
    assert_eq!(empty.app.workspace.notes()[0].id, active.id);
    assert_eq!(
        empty.app.workspace.recently_deleted_notes()[0].id,
        deleted.id
    );
    assert!(empty.app.backup_health.is_none());
}

#[test]
fn backup_health_changes_only_after_export_is_written_and_profiles_are_exclusive() {
    let temp = tempfile::tempdir().unwrap();
    let mut session = open(temp.path());
    assert_eq!(
        Session::open(SessionOptions {
            data_directory: Some(temp.path().to_path_buf())
        })
        .err()
        .unwrap()
        .code,
        "profile_in_use"
    );
    let blocked = temp.path().join("directory.json");
    std::fs::create_dir(&blocked).unwrap();
    assert!(
        session
            .apply(Command::ExportNotebook {
                path: blocked.clone(),
            })
            .is_err()
    );
    assert!(session.app.backup_health.is_none());
    let exported = temp.path().join("backup.json");
    let reply = command(
        &mut session,
        Command::ExportNotebook {
            path: exported.clone(),
        },
    );
    assert!(exported.is_file());
    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(&exported).unwrap()).unwrap();
    assert_eq!(document["kind"], "nota.desktop_transition");
    let embedded = document["backup_health"]["last_successful_export_at"]
        .as_str()
        .unwrap();
    let stored: Value =
        serde_json::from_slice(&std::fs::read(temp.path().join("backup-health.json")).unwrap())
            .unwrap();
    assert_eq!(
        stored["last_successful_export_at"].as_str().unwrap(),
        embedded
    );
    assert_eq!(reply.backup_health, "Up to date");
    assert!(reply.suggested_export_name.starts_with("nota-backup-"));
}

#[test]
fn transition_restore_keeps_accepted_state_visible_until_metadata_save_can_retry() {
    use nota_core::transition::{ThemePreference, export_desktop_transition};
    let temp = tempfile::tempdir().unwrap();
    let (completed, events) = std::sync::mpsc::channel();
    let mut session = Session::open_with_completion(
        SessionOptions {
            data_directory: Some(temp.path().to_path_buf()),
        },
        move || {
            let _ = completed.send(());
        },
    )
    .unwrap();
    std::fs::create_dir(temp.path().join("preferences.json")).unwrap();
    let note = Note::new("Imported".into(), "Never discard this".into());
    let transition = export_desktop_transition(
        std::slice::from_ref(&note),
        &[],
        ThemePreference::Dark,
        None,
    )
    .unwrap();
    let staged = command(
        &mut session,
        Command::ImportNotebook {
            json: transition.clone(),
        },
    );
    assert_eq!(staged.confirm.as_ref().unwrap().action, "Restore");
    let reply = command(&mut session, Command::AcceptConfirm);
    assert_eq!(reply.selected_note.unwrap().id, note.id);
    assert_eq!(reply.save_status, SaveStatus::Saving);
    events
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let reply = command(&mut session, Command::Snapshot);
    assert_eq!(reply.save_status, SaveStatus::Failed);
    assert_eq!(reply.notification.unwrap().tone, NotificationTone::Error);
    assert_eq!(session.app.workspace.notes(), std::slice::from_ref(&note));
    assert!(session.flush().is_err());
    std::fs::remove_dir(temp.path().join("preferences.json")).unwrap();
    session.flush().unwrap();
    assert_eq!(session.frame().save_status, SaveStatus::Saved);
    drop(session);
    let reopened = open(temp.path());
    assert_eq!(reopened.app.workspace.notes(), &[note]);
    assert_eq!(reopened.app.theme, ThemePreference::Dark);
}

#[test]
fn transition_restore_reports_backup_health_failure_and_retries_on_close() {
    use nota_core::backup::BackupHealthRecord;
    use nota_core::transition::{ThemePreference, export_desktop_transition};
    let temp = tempfile::tempdir().unwrap();
    let (completed, events) = std::sync::mpsc::channel();
    let mut session = Session::open_with_completion(
        SessionOptions {
            data_directory: Some(temp.path().to_path_buf()),
        },
        move || {
            let _ = completed.send(());
        },
    )
    .unwrap();
    std::fs::create_dir(temp.path().join("backup-health.json")).unwrap();
    let note = Note::new("From web".into(), "Preserved".into());
    let health = BackupHealthRecord {
        last_successful_export_at: chrono::Utc::now(),
    };
    let transition = export_desktop_transition(
        std::slice::from_ref(&note),
        &[],
        ThemePreference::Light,
        Some(health),
    )
    .unwrap();
    session
        .apply(Command::ImportNotebook {
            json: transition.clone(),
        })
        .unwrap();
    assert!(session.apply(Command::AcceptConfirm).is_ok());
    assert_eq!(session.app.workspace.notes(), std::slice::from_ref(&note));
    events
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    session.poll();
    assert_eq!(session.frame().save_status, SaveStatus::Failed);
    assert_eq!(
        session.frame().notification.unwrap().tone,
        NotificationTone::Error
    );
    assert!(session.flush().is_err());
    std::fs::remove_dir(temp.path().join("backup-health.json")).unwrap();
    session.flush().unwrap();
    drop(session);
    let reopened = open(temp.path());
    assert_eq!(reopened.app.workspace.notes(), &[note]);
    assert_eq!(reopened.app.theme, ThemePreference::Light);
    assert_eq!(reopened.app.backup_health, Some(health));
}

#[test]
fn an_unreadable_collection_fails_to_open_instead_of_entering_storage_recovery() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("collection.json")).unwrap();

    let opened = Session::open(SessionOptions {
        data_directory: Some(temp.path().to_path_buf()),
    });

    let recovery = opened.as_ref().ok().map(|session| session.frame().recovery);
    assert_eq!(
        recovery, None,
        "an IO read error must not open Storage Recovery"
    );
    assert_eq!(opened.err().map(|error| error.code), Some("storage"));
}
