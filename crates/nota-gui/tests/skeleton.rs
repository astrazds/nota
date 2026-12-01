use std::path::Path;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, Entity, Point, TestAppContext, WindowBounds,
    WindowOptions, px, size,
};
use nota_app::session::{Session, SessionOptions};
use nota_gui::Shell;

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/profile-2.0.0-alpha.1/collection.json"
);

fn open_shell(profile: &Path, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Shell>) {
    cx.update(gpui_kit::init);
    // The test scheduler rejects wake-ups from the save thread, so these tests do not
    // connect the save notifications. `flush_before_close` is the save path they check.
    let session = Session::open(SessionOptions {
        data_directory: Some(profile.to_path_buf()),
    })
    .unwrap();
    let (_, saved) = futures::channel::mpsc::unbounded();
    cx.update(|cx| {
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(1180.), px(800.)),
                })),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Shell::new(session, saved, window, cx)),
        )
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
        assert_eq!(shell.read(cx).frame().save_status, "saved");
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
        assert_eq!(shell.read(cx).frame().save_status, "failed");
        std::fs::remove_dir(&blocked).unwrap();
        assert!(shell.update(cx, |shell, cx| shell.flush_before_close(window, cx)));
    })
    .unwrap();
    assert_eq!(
        saved_notes(profile.path()),
        [("Must survive".to_string(), String::new())]
    );
}
