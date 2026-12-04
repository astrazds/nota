use std::path::Path;

use gpui_kit::base::test_support::texts;
use gpui_kit::component::{IconName, IconNamed as _};
use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext, AssetSource as _, Decorations, Entity, MouseButton, Point, Role,
    TestAppContext, Tiling, VisualTestContext, Window, px, size,
};
use nota_app::EditorViewMode;
use nota_app::app::SaveStatus;
use nota_app::session::{Session, SessionOptions};
use nota_gui::Shell;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/profile-2.0.0-alpha.1/collection.json"
);

fn open_shell(profile: &Path, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Shell>) {
    cx.update(nota_gui::init);
    // The test scheduler rejects wake-ups from the save thread, so these tests do not
    // connect the save notifications. `flush_before_close` is the save path they check.
    let session = Session::open(SessionOptions {
        data_directory: Some(profile.to_path_buf()),
    })
    .unwrap();
    let (_, saved) = futures::channel::mpsc::unbounded();
    cx.update(|cx| {
        let options = nota_gui::window_options(session.preferences(), cx);
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Shell::new(session, saved, window, cx))
        })
        .unwrap()
    })
}

fn saved_notes(profile: &Path) -> Vec<(String, String)> {
    let raw = std::fs::read_to_string(profile.join("collection.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    saved["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| {
            (
                note["title"].as_str().unwrap().to_string(),
                note["content"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[gpui_kit::test]
fn a_typed_note_is_in_the_collection_file_when_the_window_may_close(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        window.click("new-note", cx);
        window.click("note-title", cx);
        window.input("Groceries", cx);
        window.click("note-body", cx);
        window.input("café ☕ and 日本語", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        let may_close = shell.update(cx, |shell, cx| shell.flush_before_close(window, cx));
        assert!(may_close);
        assert_eq!(shell.read(cx).frame().save_status, SaveStatus::Saved);
    })
    .unwrap();
    assert_eq!(
        saved_notes(profile.path()),
        [("Groceries".to_string(), "café ☕ and 日本語".to_string())]
    );
}

#[gpui_kit::test]
fn a_profile_written_by_the_current_release_opens_and_selects_by_click(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        let titles: Vec<String> = shell
            .read(cx)
            .frame()
            .rows
            .iter()
            .map(|row| row.title.clone())
            .collect();
        assert_eq!(titles, ["Release plan", "日本語 📝"]);
        assert_eq!(shell.read(cx).frame().recently_deleted.len(), 1);

        window.click("toggle-notes", cx);
        window.click("note-ecfe61d4-dd6b-45f3-b4eb-98dbe22782c1", cx);
        assert_eq!(window.find("note-title").value(), Some("日本語 📝"));
        window.click("mode-write", cx);

        window.click("note-body", cx);
        window.press("ctrl-end", cx);
        window.input("追記", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    })
    .unwrap();
    assert_eq!(
        saved_notes(profile.path()),
        [
            (
                "Release plan".to_string(),
                "# Release plan\n\n- [ ] Ship café ☕\n".to_string()
            ),
            ("日本語 📝".to_string(), "本文 😀\n追記".to_string()),
        ]
    );
}

#[gpui_kit::test]
fn a_failed_flush_keeps_the_window_open_until_a_retry_succeeds(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    let blocked = profile.path().join("collection.json");
    cx.update_window(window, |_, window, cx| {
        window.click("new-note", cx);
        window.click("note-title", cx);
        window.input("Must survive", cx);
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        std::fs::create_dir(&blocked).unwrap();
        assert!(!shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
        assert_eq!(shell.read(cx).frame().save_status, SaveStatus::Failed);
        std::fs::remove_dir(&blocked).unwrap();
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    })
    .unwrap();
    assert_eq!(
        saved_notes(profile.path()),
        [("Must survive".to_string(), String::new())]
    );
}

fn painted_in(window: &mut Window, cx: &mut gpui_kit::App, id: &'static str) -> Vec<String> {
    window.draw(cx).clear(cx);
    texts(window)
        .iter()
        .filter(|text| text.path().contains(&id.into()))
        .map(|text| text.text().to_string())
        .collect()
}

#[gpui_kit::test]
fn the_top_bar_keeps_note_actions_on_the_left_and_settings_on_the_right(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, _shell) = open_shell(profile.path(), cx);
    act(cx, window, |window, _| {
        let notes = window.find("toggle-notes").bounds();
        let new_note = window.find("new-note").bounds();
        let settings = window.find("open-settings").bounds();
        let middle = window.viewport_size().width / 2.;
        assert!(notes.right() <= new_note.left());
        assert!(new_note.right() < middle);
        assert!(settings.left() > middle);
    });
}

#[gpui_kit::test]
fn a_nonempty_profile_opens_in_preview_without_repeating_the_title(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        assert_eq!(shell.read(cx).frame().view_mode, EditorViewMode::Preview);
        assert_eq!(window.find("note-title").value(), Some("Release plan"));
        assert!(window.try_find("note-body").is_none());
        let painted = painted_in(window, cx, "note-preview");
        assert!(
            painted.iter().any(|text| text.contains("Ship café")),
            "{painted:?}"
        );
        assert!(
            !painted.iter().any(|text| text.contains("Release plan")),
            "{painted:?}"
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn quick_capture_opens_write_and_the_footer_switches_view_modes(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        window.click("new-note", cx);
        assert_eq!(shell.read(cx).frame().view_mode, EditorViewMode::Write);
        assert!(window.try_find("note-body").is_some());
        assert!(window.try_find("note-preview").is_none());

        window.click("mode-preview", cx);
        assert!(window.try_find("note-body").is_none());
        assert!(window.try_find("note-preview").is_some());
    })
    .unwrap();
}

#[gpui_kit::test]
fn split_puts_preview_beside_the_editor_and_below_it_in_a_compact_window(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, _) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        window.click("mode-split", cx);
        let editor = window.find("note-body").bounds();
        let preview = window.find("note-preview").bounds();
        assert_eq!(editor.origin.y, preview.origin.y);
        assert!(preview.origin.x >= editor.origin.x + editor.size.width);
        assert_eq!(editor.size.width, preview.size.width);
    })
    .unwrap();
    VisualTestContext::from_window(window, cx).simulate_resize(size(px(560.), px(800.)));
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.draw(cx).clear(cx);
        let editor = window.find("note-body").bounds();
        let preview = window.find("note-preview").bounds();
        assert_eq!(editor.origin.x, preview.origin.x);
        assert!(preview.origin.y >= editor.origin.y + editor.size.height);
        assert!(editor.size.height >= px(340.));
        assert!(preview.size.height >= px(500.));
    })
    .unwrap();
}

#[gpui_kit::test]
fn preview_shows_raw_html_as_text_and_opens_only_allowed_links(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, _) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        window.click("new-note", cx);
        window.click("note-body", cx);
        for paragraph in [
            "<b>raw</b>",
            "[blocked](file:///etc/passwd)",
            "[allowed](https://example.com/)",
        ] {
            window.input(paragraph, cx);
            window.press("enter", cx);
            window.press("enter", cx);
        }
    })
    .unwrap();
    cx.update_window(window, |_, window, cx| {
        window.click("mode-preview", cx);
        let painted = painted_in(window, cx, "note-preview");
        assert_eq!(painted, ["<b>raw</b>", "blocked", "allowed"]);
    })
    .unwrap();
    let click_text = |cx: &mut TestAppContext, label: &str| {
        cx.update_window(window, |_, window, cx| {
            window.draw(cx).clear(cx);
            let bounds = texts(window)
                .iter()
                .find(|text| text.text() == label)
                .unwrap()
                .bounds();
            let inside = bounds.origin + Point::new(px(4.), bounds.size.height / 2.);
            window.pointer_down(inside, MouseButton::Left, cx);
            window.pointer_up(inside, MouseButton::Left, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    click_text(cx, "blocked");
    assert_eq!(cx.opened_url(), None);
    click_text(cx, "allowed");
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));
}

fn body_of(shell: &Entity<Shell>, cx: &mut TestAppContext) -> String {
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        shell
            .frame()
            .selected_note
            .as_ref()
            .unwrap()
            .content
            .clone()
    })
}

#[gpui_kit::test]
fn formatting_wraps_the_selection_as_one_undo_step_and_keeps_the_caret_in_the_editor(
    cx: &mut TestAppContext,
) {
    let profile = tempfile::tempdir().unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    let step = |cx: &mut TestAppContext, act: &dyn Fn(&mut Window, &mut gpui_kit::App)| {
        cx.update_window(window, |_, window, cx| act(window, cx))
            .unwrap();
    };
    step(cx, &|window, cx| {
        window.click("new-note", cx);
        window.click("note-body", cx);
        window.input("héllo wörld", cx);
        for _ in 0.."wörld".chars().count() {
            window.press("shift-left", cx);
        }
    });
    step(cx, &|window, cx| window.click("format-bold", cx));
    assert_eq!(body_of(&shell, cx), "héllo **wörld**");

    step(cx, &|window, cx| window.input("!", cx));
    assert_eq!(body_of(&shell, cx), "héllo **wörld**!");

    step(cx, &|window, cx| {
        window.press(&format!("{SECONDARY}-z"), cx)
    });
    step(cx, &|window, cx| {
        window.press(&format!("{SECONDARY}-z"), cx)
    });
    assert_eq!(body_of(&shell, cx), "héllo wörld");

    step(cx, &|window, cx| {
        window.press("end", cx);
        for _ in 0.."rld".chars().count() {
            window.press("left", cx);
        }
    });
    step(cx, &|window, cx| window.click("format-task-list", cx));
    assert_eq!(body_of(&shell, cx), "- [ ] héllo wörld");

    step(cx, &|window, cx| window.input("!", cx));
    assert_eq!(body_of(&shell, cx), "- [ ] héllo wö!rld");

    step(cx, &|window, cx| {
        window.press(&format!("{SECONDARY}-z"), cx)
    });
    step(cx, &|window, cx| {
        window.press(&format!("{SECONDARY}-z"), cx)
    });
    assert_eq!(body_of(&shell, cx), "héllo wörld");
}

#[gpui_kit::test]
fn formatting_tools_show_only_while_the_writing_surface_does(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, _) = open_shell(profile.path(), cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("format-bold").is_none());
        window.click("mode-split", cx);
        assert!(window.try_find("format-bold").is_some());
        window.click("mode-write", cx);
        assert!(window.try_find("format-table").is_some());
        window.click("mode-preview", cx);
        assert!(window.try_find("format-bold").is_none());
    })
    .unwrap();
}

const UNICODE_NOTE: &str = "note-ecfe61d4-dd6b-45f3-b4eb-98dbe22782c1";

fn open_fixture(cx: &mut TestAppContext) -> (tempfile::TempDir, AnyWindowHandle, Entity<Shell>) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::copy(FIXTURE, profile.path().join("collection.json")).unwrap();
    let (window, shell) = open_shell(profile.path(), cx);
    (profile, window, shell)
}

/// One user action. Editors report a change when the update ends, so each action is its own update.
fn act(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    action: impl FnOnce(&mut Window, &mut gpui_kit::App),
) {
    cx.update_window(window, |_, window, cx| action(window, cx))
        .unwrap();
    cx.run_until_parked();
}

fn row_titles(shell: &Entity<Shell>, cx: &mut TestAppContext) -> Vec<String> {
    shell.read_with(cx, |shell, _| {
        shell
            .frame()
            .rows
            .iter()
            .map(|row| row.title.clone())
            .collect()
    })
}

#[gpui_kit::test]
fn search_narrows_the_note_list_and_a_new_note_clears_it(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click("search", cx);
        window.input("café", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan"]);

    act(cx, window, |window, cx| window.click("new-note", cx));
    assert_eq!(row_titles(&shell, cx).len(), 3);
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        assert_eq!(window.find("search").value(), Some(""));
    });
}

#[gpui_kit::test]
fn pinned_and_tag_filters_narrow_the_list_and_clear_again(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click("filter-pinned", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan"]);
    act(cx, window, |window, cx| window.click("filter-all", cx));
    assert_eq!(row_titles(&shell, cx), ["Release plan", "日本語 📝"]);

    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        assert!(window.try_find("search").is_none());
        window.click("tag-Work", cx);
        assert!(window.try_find("search").is_some());
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan"]);
    act(cx, window, |window, cx| {
        window.click("clear-tag-filter", cx);
        assert!(window.try_find("clear-tag-filter").is_none());
    });
    assert_eq!(row_titles(&shell, cx).len(), 2);
}

#[gpui_kit::test]
fn tags_are_edited_with_a_suggestion_and_the_note_can_be_pinned(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    let selected = |cx: &mut TestAppContext| {
        shell.read_with(cx, |shell, _| shell.frame().selected_note.clone().unwrap())
    };
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click(UNICODE_NOTE, cx);
        window.click("edit-tags", cx);
    });
    act(cx, window, |window, cx| window.input("wo", cx));
    act(cx, window, |window, cx| {
        window.click("accept-tag-suggestion", cx)
    });
    assert_eq!(selected(cx).tags, ["Work"]);

    act(cx, window, |window, cx| {
        assert_eq!(window.find("note-tags").value(), Some("Work"));
        window.click("note-tags", cx);
        window.press("end", cx);
        window.input(", Rust", cx);
    });
    act(cx, window, |window, cx| window.press("enter", cx));
    assert_eq!(selected(cx).tags, ["Work", "Rust"]);
    act(cx, window, |window, cx| {
        assert!(window.try_find("note-tags").is_none());
        assert!(window.try_find("tag-Rust").is_some());
        window.click("toggle-pin", cx);
    });
    assert!(selected(cx).is_pinned);

    act(cx, window, |window, cx| {
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    });
    let raw = std::fs::read_to_string(profile.path().join("collection.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let note = saved["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|note| note["title"] == "日本語 📝")
        .unwrap();
    assert_eq!(note["tags"], serde_json::json!(["Work", "Rust"]));
    assert_eq!(note["is_pinned"], true);
}

const DELETED_NOTE: &str = "492c3e07-9786-4361-8050-e5474344547d";

fn deleted_count(shell: &Entity<Shell>, cx: &mut TestAppContext) -> usize {
    shell.read_with(cx, |shell, _| shell.frame().recently_deleted.len())
}

#[gpui_kit::test]
fn deleting_a_note_asks_first_with_focus_on_cancel_and_blocks_the_window(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        assert!(window.try_find("confirm-cancel").is_none());
        window.click("delete-note", cx);
    });
    act(cx, window, |window, cx| {
        assert_eq!(window.find("confirm-cancel").focused(), Some(true));
        let painted = painted_in(window, cx, "confirm");
        assert!(painted.contains(&"Move to Recently Deleted?".to_string()));
        assert!(
            painted.iter().any(|text| text.contains("Release plan")),
            "{painted:?}"
        );
        let behind = window.find("new-note").bounds().center();
        window.pointer_down(behind, MouseButton::Left, cx);
        window.pointer_up(behind, MouseButton::Left, cx);
    });
    assert_eq!(
        row_titles(&shell, cx).len(),
        2,
        "a click behind the dialog does nothing"
    );

    act(cx, window, |window, cx| window.press("enter", cx));
    act(cx, window, |window, _| {
        assert!(window.try_find("confirm-cancel").is_none());
    });
    assert_eq!(row_titles(&shell, cx).len(), 2, "Enter chose Cancel");

    act(cx, window, |window, cx| window.click("delete-note", cx));
    act(cx, window, |window, cx| window.press("escape", cx));
    assert_eq!(row_titles(&shell, cx).len(), 2, "Escape chose Cancel");

    act(cx, window, |window, cx| window.click("delete-note", cx));
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    assert_eq!(row_titles(&shell, cx), ["日本語 📝"]);
    assert_eq!(deleted_count(&shell, cx), 2);
}

#[gpui_kit::test]
fn recently_deleted_restores_one_note_and_deletes_another_for_good(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| window.click("delete-note", cx));
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        assert!(window.try_find(format!("restore-{DELETED_NOTE}")).is_none());
        window.click("toggle-recently-deleted", cx);
    });
    act(cx, window, |window, cx| {
        window.click(format!("restore-{DELETED_NOTE}"), cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Old draft", "日本語 📝"]);
    assert_eq!(deleted_count(&shell, cx), 1);

    let remaining = shell.read_with(cx, |shell, _| shell.frame().recently_deleted[0].id);
    act(cx, window, |window, cx| {
        window.click(format!("delete-{remaining}"), cx);
    });
    act(cx, window, |window, cx| {
        let painted = painted_in(window, cx, "confirm");
        assert!(painted.contains(&"Delete this note permanently?".to_string()));
        window.click("confirm-accept", cx);
    });
    assert_eq!(deleted_count(&shell, cx), 0);

    act(cx, window, |window, cx| {
        assert!(window.try_find("clear-recently-deleted").is_none());
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    });
    let raw = std::fs::read_to_string(profile.path().join("collection.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(saved["recently_deleted_notes"], serde_json::json!([]));
    assert_eq!(saved["notes"].as_array().unwrap().len(), 2);
}

#[gpui_kit::test]
fn clear_all_names_the_count_and_keeps_everything_on_cancel(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| window.click("delete-note", cx));
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click("toggle-recently-deleted", cx);
    });
    act(cx, window, |window, cx| {
        window.click("clear-recently-deleted", cx);
    });
    act(cx, window, |window, cx| {
        let painted = painted_in(window, cx, "confirm");
        assert!(
            painted
                .iter()
                .any(|text| text.contains("2 recently deleted Notes")),
            "{painted:?}"
        );
        window.click("confirm-cancel", cx);
    });
    assert_eq!(deleted_count(&shell, cx), 2);

    act(cx, window, |window, cx| {
        window.click("clear-recently-deleted", cx);
    });
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    assert_eq!(deleted_count(&shell, cx), 0);
}

fn fixture_backup(directory: &Path) -> std::path::PathBuf {
    let source = directory.join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::copy(FIXTURE, source.join("collection.json")).unwrap();
    let backup = directory.join("backup.json");
    let mut session = Session::open(SessionOptions {
        data_directory: Some(source),
    })
    .unwrap();
    session
        .apply(nota_app::command::Command::ExportNotebook {
            path: backup.clone(),
        })
        .unwrap();
    backup
}

#[gpui_kit::test]
fn save_backup_writes_the_whole_notebook_where_the_user_chooses(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        assert!(window.try_find("save-backup").is_none());
        window.click("open-backup", cx);
    });
    act(cx, window, |window, cx| {
        assert_eq!(window.find("close-backup").focused(), Some(true));
        let painted = painted_in(window, cx, "backup");
        assert!(painted.contains(&"Backup".to_string()), "{painted:?}");
        window.click("save-backup", cx);
    });
    assert!(cx.did_prompt_for_new_path());
    let target = profile.path().join("chosen.json");
    let chosen = target.clone();
    cx.simulate_new_path_selection(move |_| Some(chosen));
    cx.run_until_parked();

    let raw = std::fs::read_to_string(&target).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(saved["kind"], "nota.desktop_transition");
    assert_eq!(saved["notes"].as_array().unwrap().len(), 2);
    assert_eq!(saved["recently_deleted_notes"].as_array().unwrap().len(), 1);
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.frame().backup_health, "Up to date");
    });
    act(cx, window, |window, _| {
        assert!(window.try_find("save-backup").is_none());
    });
}

#[gpui_kit::test]
fn restore_from_backup_previews_the_file_and_restores_an_empty_notebook(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let backup = fixture_backup(profile.path());
    let empty = profile.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    let (window, shell) = open_shell(&empty, cx);
    let choose = |cx: &mut TestAppContext, path: Option<std::path::PathBuf>| {
        act(cx, window, |window, cx| {
            if window.try_find("open-backup").is_none() {
                window.click("toggle-notes", cx);
            }
            window.click("open-backup", cx);
        });
        act(cx, window, |window, cx| window.click("restore-backup", cx));
        assert!(cx.did_prompt_for_paths());
        cx.simulate_path_prompt_response(move |_| path.map(|path| vec![path]));
        cx.run_until_parked();
    };

    choose(cx, None);
    shell.read_with(cx, |shell, _| assert!(shell.frame().confirm.is_none()));

    let garbage = profile.path().join("garbage.json");
    std::fs::write(&garbage, "not a backup").unwrap();
    choose(cx, Some(garbage));
    act(cx, window, |window, cx| {
        assert!(!painted_in(window, cx, "shell-error").is_empty());
    });
    assert!(row_titles(&shell, cx).is_empty());

    choose(cx, Some(backup));
    act(cx, window, |window, cx| {
        assert!(painted_in(window, cx, "shell-error").is_empty());
        assert_eq!(window.find("confirm-cancel").focused(), Some(true));
        window.click("confirm-accept", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan", "日本語 📝"]);
    assert_eq!(deleted_count(&shell, cx), 1);
}

/// A profile whose current collection is unreadable.
fn corrupt_profile(with_previous: bool) -> tempfile::TempDir {
    use nota_app::storage::{CollectionEnvelope, NativeStore};
    let profile = tempfile::tempdir().unwrap();
    if with_previous {
        let store = NativeStore::at(profile.path());
        let previous = nota_app::Note::new("Previous".into(), "safe".into());
        store
            .save_collection(&CollectionEnvelope::new(vec![previous], vec![]))
            .unwrap();
        store.save_collection(&CollectionEnvelope::empty()).unwrap();
    }
    std::fs::write(profile.path().join("collection.json"), b"{broken").unwrap();
    profile
}

fn quarantined(profile: &Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(profile)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("collection.corrupt-")
        })
        .map(|entry| std::fs::read(entry.path()).unwrap())
        .collect()
}

#[gpui_kit::test]
fn storage_recovery_blocks_the_window_until_the_previous_snapshot_is_restored(
    cx: &mut TestAppContext,
) {
    let profile = corrupt_profile(true);
    let (window, shell) = open_shell(profile.path(), cx);
    act(cx, window, |window, cx| {
        assert_eq!(window.find("restore-previous").focused(), Some(true));
        let painted = painted_in(window, cx, "recovery");
        assert!(
            painted.contains(&"Nota could not read the saved collection".to_string()),
            "{painted:?}"
        );
        let behind = window.find("new-note").bounds().center();
        window.pointer_down(behind, MouseButton::Left, cx);
        window.pointer_up(behind, MouseButton::Left, cx);
        window.press("escape", cx);
    });
    act(cx, window, |window, cx| {
        assert!(window.try_find("restore-previous").is_some());
        window.click("restore-previous", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Previous"]);
    act(cx, window, |window, _| {
        assert!(window.try_find("restore-previous").is_none());
    });
    assert_eq!(quarantined(profile.path()), [b"{broken".to_vec()]);
}

#[gpui_kit::test]
fn storage_recovery_without_a_snapshot_starts_empty_and_keeps_the_corrupt_bytes(
    cx: &mut TestAppContext,
) {
    let profile = corrupt_profile(false);
    let (window, shell) = open_shell(profile.path(), cx);
    act(cx, window, |window, cx| {
        assert_eq!(window.find("restore-previous").disabled(), Some(true));
        assert_eq!(window.find("recovery-restore-backup").focused(), Some(true));
        window.click("restore-previous", cx);
    });
    act(cx, window, |window, cx| {
        assert!(window.try_find("start-empty").is_some());
        window.click("start-empty", cx);
    });
    assert!(row_titles(&shell, cx).is_empty());
    act(cx, window, |window, cx| {
        assert!(window.try_find("start-empty").is_none());
        window.click("new-note", cx);
    });
    assert_eq!(row_titles(&shell, cx).len(), 1, "editing works again");
    assert_eq!(quarantined(profile.path()), [b"{broken".to_vec()]);
}

#[gpui_kit::test]
fn a_backup_can_be_restored_from_storage_recovery(cx: &mut TestAppContext) {
    let profile = corrupt_profile(false);
    let backups = tempfile::tempdir().unwrap();
    let backup = fixture_backup(backups.path());
    let (window, shell) = open_shell(profile.path(), cx);
    act(cx, window, |window, cx| {
        window.click("recovery-restore-backup", cx);
    });
    cx.simulate_path_prompt_response(move |_| Some(vec![backup]));
    cx.run_until_parked();
    act(cx, window, |window, cx| window.click("confirm-cancel", cx));
    act(cx, window, |window, cx| {
        assert!(
            window.try_find("start-empty").is_some(),
            "Cancel returns to recovery"
        );
        window.click("recovery-restore-backup", cx);
    });
    let backup = backups.path().join("backup.json");
    cx.simulate_path_prompt_response(move |_| Some(vec![backup]));
    cx.run_until_parked();
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    assert_eq!(row_titles(&shell, cx), ["Release plan", "日本語 📝"]);
    act(cx, window, |window, _| {
        assert!(window.try_find("start-empty").is_none());
    });
    assert_eq!(quarantined(profile.path()), [b"{broken".to_vec()]);
}

fn window_is_dark(cx: &mut TestAppContext) -> bool {
    use gpui_kit::component::ActiveTheme as _;
    cx.update(|cx| cx.theme().is_dark())
}

#[gpui_kit::test]
fn the_theme_choice_restyles_the_window_and_is_stored(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| window.click("open-settings", cx));
    act(cx, window, |window, cx| {
        assert_eq!(window.find("close-settings").focused(), Some(true));
        window.click("theme-dark", cx);
    });
    assert!(window_is_dark(cx));
    let stored = std::fs::read_to_string(profile.path().join("preferences.json")).unwrap();
    assert!(stored.contains("dark"), "{stored}");

    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.frame().theme, nota_app::ThemePreference::Dark);
    });
    act(cx, window, |window, cx| window.click("theme-light", cx));
    assert!(!window_is_dark(cx));
    shell.read_with(cx, |shell, _| {
        assert_eq!(shell.frame().theme, nota_app::ThemePreference::Light);
    });
}

#[gpui_kit::test]
fn settings_lists_the_markdown_syntax_and_closes_on_escape(cx: &mut TestAppContext) {
    let (_profile, window, _shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        assert!(window.try_find("close-settings").is_none());
        window.click("open-settings", cx);
    });
    act(cx, window, |window, cx| {
        let painted = painted_in(window, cx, "settings");
        for expected in ["Settings", "Markdown syntax", "**bold**", "- [ ] Task"] {
            assert!(painted.contains(&expected.to_string()), "{painted:?}");
        }
        window.press("escape", cx);
    });
    act(cx, window, |window, _| {
        assert!(window.try_find("close-settings").is_none());
    });
}

#[gpui_kit::test]
fn about_nota_shows_the_version_and_where_notes_are_stored(cx: &mut TestAppContext) {
    let (profile, window, _shell) = open_fixture(cx);
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click("open-about", cx);
    });
    act(cx, window, |window, cx| {
        let painted = painted_in(window, cx, "about");
        let expected = [
            "About Nota".to_string(),
            format!("Nota {}", env!("CARGO_PKG_VERSION")),
            profile.path().display().to_string(),
            "No corrupt payload quarantine".to_string(),
        ];
        for text in expected {
            assert!(painted.contains(&text), "{text:?} not in {painted:?}");
        }
        window.click("close-about", cx);
    });
    act(cx, window, |window, _| {
        assert!(window.try_find("close-about").is_none());
    });
}

#[cfg(target_os = "macos")]
const SECONDARY: &str = "cmd";
#[cfg(not(target_os = "macos"))]
const SECONDARY: &str = "ctrl";

fn selected_title(shell: &Entity<Shell>, cx: &mut TestAppContext) -> String {
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        shell.frame().selected_note.as_ref().unwrap().title.clone()
    })
}

#[gpui_kit::test]
fn quick_capture_puts_the_caret_in_the_note_title(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| window.click("new-note", cx));
    act(cx, window, |window, cx| window.input("From the button", cx));
    assert_eq!(selected_title(&shell, cx), "From the button");

    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| {
        window.press(&format!("{SECONDARY}-n"), cx);
    });
    act(cx, window, |window, cx| {
        assert!(
            window.try_find("search").is_none(),
            "Quick Capture closes the drawer"
        );
        window.input("From the shortcut", cx);
    });
    assert_eq!(selected_title(&shell, cx), "From the shortcut");
    assert_eq!(row_titles(&shell, cx).len(), 4);
}

#[gpui_kit::test]
fn the_notes_drawer_takes_focus_blocks_the_editor_and_gives_focus_back(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    let pinned = |cx: &mut TestAppContext| {
        shell.read_with(cx, |shell, _| {
            shell.frame().selected_note.as_ref().unwrap().is_pinned
        })
    };
    act(cx, window, |window, cx| window.click("note-title", cx));
    act(cx, window, |window, cx| {
        window.press(&format!("{SECONDARY}-f"), cx);
    });
    act(cx, window, |window, cx| {
        assert_eq!(window.find("search").focused(), Some(true));
        window.input("café", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan"]);

    act(cx, window, |window, cx| {
        let editor_control = window.find("toggle-pin").bounds().center();
        window.pointer_down(editor_control, MouseButton::Left, cx);
        window.pointer_up(editor_control, MouseButton::Left, cx);
    });
    assert!(pinned(cx), "the click did not reach the editor");
    act(cx, window, |window, _| {
        assert!(
            window.try_find("search").is_none(),
            "a click outside closes the drawer"
        );
        assert_eq!(window.find("note-title").focused(), Some(true));
    });

    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| {
        assert!(window.try_find("search").is_some());
        window.press("escape", cx);
    });
    act(cx, window, |window, _| {
        assert!(window.try_find("search").is_none());
    });
}

#[gpui_kit::test]
fn a_global_notification_leaves_after_three_seconds_or_on_dismiss(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    let message = |cx: &mut TestAppContext| {
        shell.read_with(cx, |shell, _| {
            shell
                .frame()
                .notification
                .as_ref()
                .map(|notification| notification.message.clone())
        })
    };
    let target = profile.path().join("chosen.json");
    let save = |cx: &mut TestAppContext| {
        act(cx, window, |window, cx| {
            if window.try_find("open-backup").is_none() {
                window.click("toggle-notes", cx);
            }
            window.click("open-backup", cx);
        });
        act(cx, window, |window, cx| window.click("save-backup", cx));
        let chosen = target.clone();
        cx.simulate_new_path_selection(move |_| Some(chosen));
        cx.run_until_parked();
    };

    act(cx, window, |window, _| {
        assert!(window.try_find("dismiss-notification").is_none());
    });
    save(cx);
    assert_eq!(message(cx).as_deref(), Some("Backup exported"));
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(2900));
    cx.run_until_parked();
    assert!(message(cx).is_some(), "still shown before three seconds");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(message(cx), None);

    save(cx);
    act(cx, window, |window, cx| {
        window.click("dismiss-notification", cx);
    });
    assert_eq!(message(cx), None);
}

/// The height of each text block painted inside `scope`, keyed by its text.
fn painted_heights(
    window: &mut Window,
    cx: &mut gpui_kit::App,
    scope: &'static str,
) -> Vec<(String, f32)> {
    window.draw(cx).clear(cx);
    texts(window)
        .iter()
        .filter(|text| text.path().contains(&scope.into()))
        .map(|text| (text.text().to_string(), text.bounds().size.height.into()))
        .collect()
}

#[gpui_kit::test]
fn status_text_is_drawn_at_the_size_of_a_button_label(cx: &mut TestAppContext) {
    let (_profile, window, _shell) = open_fixture(cx);
    // A button draws its label at 0.875 rem with a line height of 1.25. Layout
    // rounds each box to the pixel grid, and body text is two pixels taller.
    let status_line = cx
        .update_window(window, |_, window, _| {
            f32::from(window.rem_size()) * 0.875 * 1.25
        })
        .unwrap();
    let health = "No backup yet".to_string();
    let mut status = Vec::new();
    act(cx, window, |window, cx| {
        for scope in ["word-count", "note-date", "save-status"] {
            status.extend(painted_heights(window, cx, scope));
        }
        window.click("toggle-notes", cx);
    });
    act(cx, window, |window, cx| {
        let drawer = painted_heights(window, cx, "notes-drawer-trap");
        status.extend(drawer.into_iter().filter(|(text, _)| *text == health));
        window.click("open-backup", cx);
    });
    act(cx, window, |window, cx| {
        let panel = painted_heights(window, cx, "backup");
        status.extend(panel.into_iter().filter(|(text, _)| *text == health));
        window.click("close-backup", cx);
    });
    act(cx, window, |window, cx| window.click("open-about", cx));
    act(cx, window, |window, cx| {
        let values = [health.as_str(), "No corrupt payload quarantine"];
        let about = painted_heights(window, cx, "about");
        status.extend(
            about
                .into_iter()
                .filter(|(text, _)| values.contains(&text.as_str())),
        );
    });

    let texts: Vec<&str> = status.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(texts.len(), 7, "{texts:?}");
    for text in [
        "5 words",
        "saved",
        "No backup yet",
        "No corrupt payload quarantine",
    ] {
        assert!(texts.contains(&text), "{text:?} not in {texts:?}");
    }
    for (text, height) in status {
        assert!((height - status_line).abs() < 0.5, "{text:?} is {height}px");
    }
}

#[gpui_kit::test]
fn the_window_uses_notas_paper_palette_and_font_families(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::{Hsla, rgb};
    let (_profile, window, _shell) = open_fixture(cx);
    let background = |cx: &mut TestAppContext| cx.update(|cx| cx.theme().background);
    let paper: Hsla = rgb(0xFDFCF9).into();
    let dark_paper: Hsla = rgb(0x25221F).into();

    act(cx, window, |window, cx| window.click("open-settings", cx));
    act(cx, window, |window, cx| window.click("theme-light", cx));
    assert_eq!(background(cx), paper);
    act(cx, window, |window, cx| window.click("theme-dark", cx));
    assert_eq!(background(cx), dark_paper);

    // The test text system does not load fonts. A live run checks that they render.
    cx.update(|cx| {
        assert_eq!(cx.theme().font_family.as_ref(), "Source Sans 3");
        assert_eq!(cx.theme().mono_font_family.as_ref(), "Source Code Pro");
    });
}

#[gpui_kit::test]
fn the_window_reopens_at_the_size_it_was_closed_at(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    let viewport = |cx: &mut TestAppContext, window: AnyWindowHandle| {
        cx.update_window(window, |_, window, _| window.viewport_size())
            .unwrap()
    };
    assert_eq!(
        viewport(cx, window),
        size(px(1180.), px(760.)),
        "the default size"
    );

    VisualTestContext::from_window(window, cx).simulate_resize(size(px(900.), px(640.)));
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    });
    cx.update_window(window, |_, window, _| window.remove_window())
        .unwrap();
    drop(shell);
    cx.run_until_parked();

    let (reopened, _shell) = open_shell(profile.path(), cx);
    assert_eq!(viewport(cx, reopened), size(px(900.), px(640.)));
}

#[gpui_kit::test]
fn a_stored_window_size_that_is_too_small_is_raised(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    std::fs::write(
        profile.path().join("preferences.json"),
        r#"{"theme":"light","window_width":10,"window_height":-5}"#,
    )
    .unwrap();
    let (window, _shell) = open_shell(profile.path(), cx);
    let viewport = cx
        .update_window(window, |_, window, _| window.viewport_size())
        .unwrap();
    assert_eq!(viewport, size(px(360.), px(400.)));
}

#[gpui_kit::test]
fn a_launch_error_shows_in_a_window_until_close(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let options = || SessionOptions {
        data_directory: Some(profile.path().to_path_buf()),
    };
    let _running = nota_gui::open_session(options()).unwrap();
    let second = nota_gui::open_session(options()).map_err(|error| error.message);
    cx.update(|cx| nota_gui::open(second, cx));

    let windows = cx.windows();
    assert_eq!(windows.len(), 1, "a window opens for the error");
    cx.update_window(windows[0], |_, window, cx| {
        window.draw(cx).clear(cx);
        let shown: Vec<String> = texts(window)
            .iter()
            .map(|text| text.text().to_string())
            .collect();
        assert!(
            shown.contains(&"Nota could not open".to_string()),
            "{shown:?}"
        );
        assert!(
            shown.contains(&"Nota is already open with this notebook.".to_string()),
            "{shown:?}"
        );
        window.click("launch-error-close", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(cx.windows().is_empty(), "Close closes the window");
}

#[gpui_kit::test]
fn a_long_launch_error_keeps_close_inside_the_window(cx: &mut TestAppContext) {
    let folder = r"C:\Users\someone\AppData\Local\Nota\deeper-folder-abcdefghijklmnopqrstuvwxyz";
    let message = format!(
        "storage operation failed for {}\\collection.json: Access is denied. (os error 5)",
        [folder; 6].join("\\")
    );
    cx.update(|cx| nota_gui::open(Err(message), cx));

    let windows = cx.windows();
    cx.update_window(windows[0], |_, window, cx| {
        window.draw(cx).clear(cx);
        let viewport = window.viewport_size();
        let close = window.find("launch-error-close").bounds();
        assert!(
            close.bottom_right().y <= viewport.height && close.bottom_right().x <= viewport.width,
            "Close at {close:?} lies outside the {viewport:?} window"
        );
    })
    .unwrap();
}

fn decorate_as_client(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.simulate_window_decorations_change(
        window,
        Decorations::Client {
            tiling: Tiling::default(),
        },
    );
    cx.run_until_parked();
}

#[gpui_kit::test]
fn nota_draws_a_title_bar_only_where_the_desktop_draws_none(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, _shell) = open_shell(profile.path(), cx);
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("title-bar").is_none());
    });

    decorate_as_client(cx, window);
    act(cx, window, |window, cx| {
        window.render_frame(cx);
        let bar = window.find("title-bar").bounds();
        let notes = window.find("toggle-notes").bounds();
        assert!(bar.bottom() <= notes.top(), "{bar:?} overlaps {notes:?}");
    });
}

#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn the_drawn_close_button_saves_the_note_before_the_window_closes(cx: &mut TestAppContext) {
    let profile = tempfile::tempdir().unwrap();
    let (window, _shell) = open_shell(profile.path(), cx);
    decorate_as_client(cx, window);
    act(cx, window, |window, cx| {
        window.click("new-note", cx);
        window.click("note-title", cx);
        window.input("Kept on close", cx);
    });
    act(cx, window, |window, cx| window.click("close", cx));

    assert!(
        cx.windows().is_empty(),
        "the close button closes the window"
    );
    assert_eq!(
        saved_notes(profile.path()),
        [("Kept on close".to_string(), String::new())]
    );
}

#[gpui_kit::test]
fn a_launch_error_under_a_drawn_title_bar_keeps_close_inside_the_window(cx: &mut TestAppContext) {
    cx.update(|cx| nota_gui::open(Err("collection.json: Is a directory".to_string()), cx));
    let window = cx.windows()[0];
    decorate_as_client(cx, window);

    cx.update_window(window, |_, window, cx| {
        window.draw(cx).clear(cx);
        let viewport = window.viewport_size();
        let bar = window.find("title-bar").bounds();
        let close = window.find("launch-error-close").bounds();
        assert!(bar.bottom() <= close.top(), "{bar:?} overlaps {close:?}");
        assert!(
            close.bottom() <= viewport.height,
            "Close at {close:?} lies outside the {viewport:?} window"
        );
    })
    .unwrap();
}

#[test]
fn every_title_bar_button_icon_is_bundled() {
    for icon in [
        IconName::WindowClose,
        IconName::WindowMinimize,
        IconName::WindowMaximize,
        IconName::WindowRestore,
    ] {
        let path = icon.path();
        assert!(
            nota_gui::Icons.load(&path).unwrap().is_some(),
            "{path} is not bundled"
        );
    }
}

fn merge_backup_of_the_first_note(directory: &Path) -> std::path::PathBuf {
    let collection: serde_json::Value =
        serde_json::from_slice(&std::fs::read(FIXTURE).unwrap()).unwrap();
    let mut note = collection["notes"][0].clone();
    note["created"] = "2020-01-01T00:00:00Z".into();
    note["last_modified"] = "2020-01-02T00:00:00Z".into();
    note["title"] = "Restored title".into();
    note["content"] = "Restored body".into();
    note["tags"] = serde_json::json!(["Restored"]);
    let backup = directory.join("merge.json");
    let flat =
        serde_json::json!({ "kind": "noter.flat_collection", "version": 1, "notes": [note] });
    std::fs::write(&backup, serde_json::to_vec(&flat).unwrap()).unwrap();
    backup
}

#[gpui_kit::test]
fn a_backup_merge_that_replaces_the_open_note_reloads_the_editor(cx: &mut TestAppContext) {
    let (profile, window, shell) = open_fixture(cx);
    let backup = merge_backup_of_the_first_note(profile.path());
    act(cx, window, |window, cx| {
        assert_eq!(window.find("note-title").value(), Some("Release plan"));
        window.click("mode-write", cx);
        window.click("edit-tags", cx);
    });
    act(cx, window, |window, cx| {
        window.click("toggle-notes", cx);
        window.click("open-backup", cx);
    });
    act(cx, window, |window, cx| window.click("restore-backup", cx));
    cx.simulate_path_prompt_response(move |_| Some(vec![backup]));
    cx.run_until_parked();
    act(cx, window, |window, cx| {
        let prompt = painted_in(window, cx, "confirm").join(" ");
        assert!(
            prompt.contains("1 note in this notebook is newer"),
            "{prompt}"
        );
        window.click("confirm-accept", cx);
    });
    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| {
        assert_eq!(window.find("note-title").value(), Some("Restored title"));
        assert_eq!(
            window.find_by_label("Note body").value(),
            Some("Restored body")
        );
        assert_eq!(window.find("note-tags").value(), Some("Restored"));
        window.click("note-title", cx);
        window.press("end", cx);
        window.input("!", cx);
    });
    act(cx, window, |window, cx| {
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
        window.remove_window();
    });
    drop(shell);
    cx.run_until_parked();

    let (reopened, shell) = open_shell(profile.path(), cx);
    assert_eq!(selected_title(&shell, cx), "Restored title!");
    act(cx, reopened, |window, cx| {
        window.click("mode-write", cx);
    });
    act(cx, reopened, |window, _| {
        assert_eq!(window.find("note-title").value(), Some("Restored title!"));
        assert_eq!(
            window.find_by_label("Note body").value(),
            Some("Restored body")
        );
        assert!(window.try_find("tag-Restored").is_some());
    });
}

#[gpui_kit::test]
fn a_keyboard_user_opens_a_filtered_search_result(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| window.input("日本語", cx));
    assert_eq!(row_titles(&shell, cx), ["日本語 📝"]);
    act(cx, window, |window, cx| {
        let row = window.find(UNICODE_NOTE);
        assert_eq!(row.role(), Some(Role::Button));
        assert_eq!(row.label(), Some("日本語 📝"));
        for stop in ["filter-all", "filter-pinned", UNICODE_NOTE] {
            window.press("tab", cx);
            assert_eq!(window.find(stop).focused(), Some(true), "{stop}");
        }
        window.press("enter", cx);
    });
    assert_eq!(selected_title(&shell, cx), "日本語 📝");
    act(cx, window, |window, _| {
        assert!(
            window.try_find("search").is_none(),
            "selection closes the drawer"
        );
        assert_eq!(window.find("note-title").value(), Some("日本語 📝"));
    });
}

const UNICODE_ID: &str = "ecfe61d4-dd6b-45f3-b4eb-98dbe22782c1";

#[gpui_kit::test]
fn a_keyboard_user_pins_and_deletes_another_note_from_its_row(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    let pin = format!("pin-note-{UNICODE_ID}");
    let delete = format!("delete-note-{UNICODE_ID}");
    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| window.input("日本語", cx));
    act(cx, window, |window, cx| {
        assert_eq!(window.find(pin.clone()).label(), Some("Pin 日本語 📝"));
        for stop in ["filter-all", "filter-pinned", UNICODE_NOTE, pin.as_str()] {
            window.press("tab", cx);
            assert_eq!(
                window.find(stop.to_string()).focused(),
                Some(true),
                "{stop}"
            );
        }
        window.press("enter", cx);
    });
    act(cx, window, |window, cx| {
        assert_eq!(window.find(pin.clone()).label(), Some("Unpin 日本語 📝"));
        assert_eq!(window.find("search").value(), Some("日本語"));
        assert_eq!(window.find("note-title").value(), Some("Release plan"));
        window.press("tab", cx);
        assert_eq!(window.find(delete.clone()).focused(), Some(true));
        assert_eq!(
            window.find(delete.clone()).label(),
            Some("Move 日本語 📝 to recently deleted")
        );
        window.press("enter", cx);
    });
    assert_eq!(selected_title(&shell, cx), "Release plan");
    assert!(shell.read_with(cx, |shell, _| shell.frame().rows[0].is_pinned));

    act(cx, window, |window, cx| {
        let prompt = painted_in(window, cx, "confirm").join(" ");
        assert!(prompt.contains("日本語 📝"), "{prompt}");
        assert_eq!(window.find("confirm-cancel").focused(), Some(true));
        window.press("escape", cx);
    });
    act(cx, window, |window, _| {
        assert!(window.try_find("confirm-cancel").is_none());
        assert_eq!(window.find(delete.clone()).focused(), Some(true));
        assert_eq!(window.find("search").value(), Some("日本語"));
    });
    assert_eq!(row_titles(&shell, cx), ["日本語 📝"]);
    assert_eq!(selected_title(&shell, cx), "Release plan");

    act(cx, window, |window, cx| window.press("enter", cx));
    act(cx, window, |window, cx| window.click("confirm-accept", cx));
    act(cx, window, |window, _| {
        assert!(window.try_find(delete.clone()).is_none());
        assert_eq!(window.find("search").focused(), Some(true));
        assert_eq!(window.find("search").value(), Some("日本語"));
        assert_eq!(window.find("note-title").value(), Some("Release plan"));
    });
    assert!(row_titles(&shell, cx).is_empty());
    assert_eq!(deleted_count(&shell, cx), 2);
    assert_eq!(selected_title(&shell, cx), "Release plan");

    act(cx, window, |window, cx| {
        window.click("toggle-recently-deleted", cx)
    });
    act(cx, window, |window, cx| {
        window.click(format!("restore-{UNICODE_ID}"), cx);
    });
    assert_eq!(row_titles(&shell, cx), ["日本語 📝"]);
    assert!(shell.read_with(cx, |shell, _| shell.frame().rows[0].is_pinned));
    assert_eq!(deleted_count(&shell, cx), 1);
}

#[gpui_kit::test]
fn unpinning_the_only_pinned_row_returns_keyboard_focus_to_search(cx: &mut TestAppContext) {
    let (_profile, window, shell) = open_fixture(cx);
    let id = shell.read_with(cx, |shell, _| {
        shell.frame().selected_note.as_ref().unwrap().id
    });
    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| {
        window.press("tab", cx);
        window.press("tab", cx);
        window.press("enter", cx);
    });
    act(cx, window, |window, cx| {
        window.press("tab", cx);
        window.press("tab", cx);
        assert_eq!(window.find(format!("pin-note-{id}")).focused(), Some(true));
        window.press("enter", cx);
    });
    act(cx, window, |window, _| {
        assert!(window.try_find(format!("pin-note-{id}")).is_none());
        assert_eq!(window.find("search").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn deleting_the_open_note_from_its_row_opens_the_next_and_long_titles_keep_their_actions(
    cx: &mut TestAppContext,
) {
    let (_profile, window, shell) = open_fixture(cx);
    let long = "A very long Note Title that keeps going well past the width of the drawer";
    act(cx, window, |window, cx| window.click("new-note", cx));
    act(cx, window, |window, cx| window.input(long, cx));
    let id = shell.read_with(cx, |shell, _| {
        shell.frame().selected_note.clone().unwrap().id
    });
    let delete = format!("delete-note-{id}");
    act(cx, window, |window, cx| window.click("toggle-notes", cx));
    act(cx, window, |window, cx| {
        let drawer = window.find("notes-drawer-trap").bounds();
        let row = window.find(format!("note-{id}")).bounds();
        let pin = window.find(format!("pin-note-{id}")).bounds();
        let trash = window.find(delete.clone()).bounds();
        assert!(row.right() <= pin.left(), "{row:?} {pin:?}");
        assert!(pin.right() <= trash.left(), "{pin:?} {trash:?}");
        assert!(trash.right() <= drawer.right(), "{trash:?} {drawer:?}");
        window.click(delete.clone(), cx);
    });
    act(cx, window, |window, cx| {
        let prompt = painted_in(window, cx, "confirm").join(" ");
        assert!(prompt.contains(long), "{prompt}");
        window.click("confirm-accept", cx);
    });
    assert_eq!(row_titles(&shell, cx), ["Release plan", "日本語 📝"]);
    assert_eq!(selected_title(&shell, cx), "Release plan");
    act(cx, window, |window, _| {
        assert!(window.try_find("search").is_some());
        assert_eq!(window.find("note-title").value(), Some("Release plan"));
    });
}
