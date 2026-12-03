use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use nota_app::command::Command;
use nota_app::session::{Session, SessionError, SessionOptions};
use nota_app::{Frame, MarkdownCommand, ThemePreference};
use uuid::Uuid;

use crate::theme::Glyph;

mod dialog;
mod drawer;
mod editor;

/// Opens the profile. The receiver yields once for each finished background save.
pub fn open_session(
    options: SessionOptions,
) -> Result<(Session, UnboundedReceiver<()>), SessionError> {
    let (finished, saved) = unbounded();
    let session = Session::open_with_completion(options, move || {
        let _ = finished.unbounded_send(());
    })?;
    Ok((session, saved))
}

/// A panel the user opened. The `Session` does not know about these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Panel {
    Backup,
    Settings,
    About,
}

/// The root view.
pub struct Shell {
    session: Session,
    frame: Frame,
    loaded: Option<Uuid>,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
    search: Entity<InputState>,
    tags: Entity<InputState>,
    tags_loaded: bool,
    /// The theme mode the window was last styled for.
    themed: Option<ThemeMode>,
    deleted_open: bool,
    panel: Option<Panel>,
    modal_focus: FocusHandle,
    dialog_focus: FocusHandle,
    /// What had focus before a modal opened. `Some` while one is open.
    focus_before_modal: Option<Option<FocusHandle>>,
    drawer_focus: FocusHandle,
    /// What had focus before the Notes drawer opened. `Some` while it is open.
    focus_before_drawer: Option<Option<FocusHandle>>,
    /// The notification that already has a dismissal timer.
    notification_scheduled: Option<u64>,
    error: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
    _saves: Task<()>,
}

impl Shell {
    pub fn new(
        session: Session,
        mut saved: UnboundedReceiver<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("Untitled"));
        let body = cx.new(|cx| TextareaState::new(window, cx));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search notes"));
        let tags =
            cx.new(|cx| InputState::new(window, cx).placeholder("Add tags, separated by commas"));
        let subscriptions = vec![
            cx.subscribe_in(&title, window, Self::editor_changed),
            cx.subscribe_in(&body, window, Self::editor_changed),
            cx.subscribe_in(&search, window, Self::search_changed),
            cx.subscribe_in(&tags, window, Self::tags_changed),
            cx.observe_window_appearance(window, |shell, window, cx| shell.painted(window, cx)),
            cx.observe_window_bounds(window, |shell, window, cx| {
                let width_px = window_width(window);
                shell.dispatch(Command::Resize { width_px }, window, cx);
            }),
        ];
        let saves = cx.spawn_in(window, async move |shell, cx| {
            while saved.next().await.is_some() {
                let alive = shell.update_in(cx, |shell, window, cx| {
                    shell.dispatch(Command::Snapshot, window, cx);
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let closing = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            closing
                .update(cx, |shell, cx| shell.flush_before_close(window, cx))
                .unwrap_or(true)
        });
        let frame = session.frame();
        let mut shell = Self {
            session,
            frame,
            loaded: None,
            title,
            body,
            search,
            tags,
            tags_loaded: false,
            themed: None,
            deleted_open: false,
            panel: None,
            modal_focus: cx.focus_handle(),
            dialog_focus: cx.focus_handle(),
            focus_before_modal: None,
            drawer_focus: cx.focus_handle(),
            focus_before_drawer: None,
            notification_scheduled: None,
            error: None,
            _subscriptions: subscriptions,
            _saves: saves,
        };
        let width_px = window_width(window);
        shell.dispatch(Command::Resize { width_px }, window, cx);
        shell
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    fn dispatch(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        let row_action = matches!(command, Command::TogglePin { .. } | Command::AcceptConfirm);
        let visible_rows = self.frame.rows.len();
        let applied = self.session.apply(command);
        self.error = applied.err().map(|error| error.message.clone().into());
        self.painted(window, cx);
        if row_action
            && self.frame.drawer_open
            && !self.modal_is_open()
            && self.frame.rows.len() < visible_rows
        {
            self.search.focus_handle(cx).focus(window, cx);
        }
    }

    /// Formats the body selection as one undo step and keeps the caret in the editor.
    fn format(&mut self, kind: MarkdownCommand, window: &mut Window, cx: &mut Context<Self>) {
        let selection = self.body.read(cx).selected_range();
        let formatted = self.session.format(
            &self.body.read(cx).value(),
            selection.start,
            selection.end,
            kind,
        );
        self.error = formatted
            .as_ref()
            .err()
            .map(|error| error.message.clone().into());
        self.painted(window, cx);
        let Ok(edit) = formatted else {
            return;
        };
        // `set_value` would clear the undo history, so only the edited range is replaced.
        self.body.update(cx, |body, cx| {
            body.set_selected_range(edit.replaced, cx);
            body.replace(edit.replacement, window, cx);
            body.set_selected_range(edit.selection, cx);
            body.focus(window, cx);
        });
        self.push_edit(window, cx);
    }

    /// Returns whether the window may close. A failed flush keeps it open for a retry.
    pub fn flush_before_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // The restored size, so a maximized window does not reopen screen-sized.
        let size = window.window_bounds().get_bounds().size;
        self.session.remember_window_size(
            f32::from(size.width).round() as i32,
            f32::from(size.height).round() as i32,
        );
        let flushed = self.session.flush();
        self.error = flushed
            .as_ref()
            .err()
            .map(|error| error.message.clone().into());
        self.painted(window, cx);
        flushed.is_ok()
    }

    fn painted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let frame = self.session.frame();
        let confirmed_replacement = self.frame.confirm.is_some()
            && frame.confirm.is_none()
            && self.frame.selected_note != frame.selected_note;
        self.frame = frame;
        let mode = match self.frame.theme {
            ThemePreference::Light => ThemeMode::Light,
            ThemePreference::Dark => ThemeMode::Dark,
            ThemePreference::System => window.appearance().into(),
        };
        if self.themed.replace(mode) != Some(mode) {
            crate::theme::apply(mode, window, cx);
        }
        let selected = self.frame.selected_note.as_ref();
        if selected.map(|note| note.id) != self.loaded || confirmed_replacement {
            self.loaded = selected.map(|note| note.id);
            let (title, content) = selected
                .map(|note| (note.title.clone(), note.content.clone()))
                .unwrap_or_default();
            self.title
                .update(cx, |state, cx| state.set_value(title, window, cx));
            self.body
                .update(cx, |state, cx| state.set_value(content, window, cx));
            self.tags_loaded = false;
        }
        if self.search.read(cx).value() != self.frame.search_input {
            let query = self.frame.search_input.clone();
            self.search
                .update(cx, |state, cx| state.set_value(query, window, cx));
        }
        if !self.frame.editing_tags {
            self.tags_loaded = false;
        } else if !self.tags_loaded {
            self.tags_loaded = true;
            self.load_tags(window, cx);
            self.tags.update(cx, |state, cx| state.focus(window, cx));
        }
        let search = self.search.focus_handle(cx);
        move_focus(
            &mut self.focus_before_drawer,
            self.frame.drawer_open,
            &search,
            window,
            cx,
        );
        let modal_open = self.modal_is_open();
        move_focus(
            &mut self.focus_before_modal,
            modal_open,
            &self.modal_focus,
            window,
            cx,
        );
        if self.session.take_focus_title() {
            self.title.update(cx, |state, cx| state.focus(window, cx));
        }
        self.schedule_notification_dismissal(window, cx);
        cx.notify();
    }

    /// A Global Notification leaves by itself after a short time.
    fn schedule_notification_dismissal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.frame.notification.is_none() {
            return;
        }
        let generation = self.session.app.notification_generation();
        if self.notification_scheduled.replace(generation) == Some(generation) {
            return;
        }
        cx.spawn_in(window, async move |shell, cx| {
            cx.background_executor().timer(NOTIFICATION_TIME).await;
            let _ = shell.update_in(cx, |shell, window, cx| {
                shell.dispatch(Command::DismissNotification { generation }, window, cx);
            });
        })
        .detach();
    }

    fn dismiss_notification(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let generation = self.session.app.notification_generation();
        self.dispatch(Command::DismissNotification { generation }, window, cx);
    }

    /// Ctrl+N captures a Note. Ctrl+F opens the Notes drawer on Search.
    fn shortcut(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !event.keystroke.modifiers.secondary(cx) || self.modal_is_open() {
            return;
        }
        match event.keystroke.key.as_str() {
            "n" => self.dispatch(Command::NewNote, window, cx),
            "f" if self.frame.drawer_open => self.search.update(cx, |search, cx| {
                search.focus(window, cx);
            }),
            "f" => self.dispatch(Command::ToggleNavigation, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn set_panel(&mut self, panel: Option<Panel>, window: &mut Window, cx: &mut Context<Self>) {
        self.panel = panel;
        self.painted(window, cx);
    }

    /// Asks where to write the backup, then exports the whole notebook there.
    fn save_backup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_panel(None, window, cx);
        let directory = std::env::home_dir().unwrap_or_else(|| self.frame.data_directory.clone());
        let chosen = cx.prompt_for_new_path(&directory, Some(&self.frame.suggested_export_name));
        cx.spawn_in(window, async move |shell, cx| {
            let outcome = match chosen.await {
                Ok(Ok(Some(path))) => Ok(Command::ExportNotebook { path }),
                Ok(Ok(None)) | Err(_) => return,
                Ok(Err(error)) => Err(error.to_string()),
            };
            let _ = shell.update_in(cx, |shell, window, cx| shell.finish(outcome, window, cx));
        })
        .detach();
    }

    /// Asks for a backup file and stages it. The `Session` then asks for confirmation.
    fn restore_backup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_panel(None, window, cx);
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Restore from backup".into()),
        });
        cx.spawn_in(window, async move |shell, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Ok(None)) | Err(_) => None,
                Ok(Err(error)) => {
                    let outcome = Err(error.to_string());
                    let _ =
                        shell.update_in(cx, |shell, window, cx| shell.finish(outcome, window, cx));
                    return;
                }
            };
            let Some(path) = path else {
                return;
            };
            let outcome = cx
                .background_spawn(async move { std::fs::read_to_string(path) })
                .await
                .map(|json| Command::ImportNotebook { json })
                .map_err(|error| format!("The backup file could not be read: {error}"));
            let _ = shell.update_in(cx, |shell, window, cx| shell.finish(outcome, window, cx));
        })
        .detach();
    }

    fn finish(
        &mut self,
        outcome: Result<Command, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match outcome {
            Ok(command) => self.dispatch(command, window, cx),
            Err(message) => {
                self.error = Some(message.into());
                cx.notify();
            }
        }
    }

    fn editor_changed<E>(
        &mut self,
        _: &Entity<E>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::Change) {
            self.push_edit(window, cx);
        }
    }

    fn search_changed(
        &mut self,
        search: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = search.read(cx).value().to_string();
        if matches!(event, InputEvent::Change) && query != self.frame.search_input {
            self.dispatch(Command::Search { query }, window, cx);
        }
    }

    fn tags_changed(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.push_edit(window, cx),
            InputEvent::PressEnter { .. } => self.dispatch(Command::FinishEditTags, window, cx),
            _ => {}
        }
    }

    /// Applies the first matching existing Tag to the Note and shows the result.
    fn accept_tag_suggestion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.tags.read(cx).value().to_string();
        self.dispatch(Command::AcceptTagSuggestion { input }, window, cx);
        self.load_tags(window, cx);
    }

    fn load_tags(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tags = self
            .frame
            .selected_note
            .as_ref()
            .map(|note| note.tags.join(", "))
            .unwrap_or_default();
        self.tags
            .update(cx, |state, cx| state.set_value(tags, window, cx));
    }

    fn push_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.frame.selected_note.as_ref() else {
            return;
        };
        let command = Command::EditNote {
            id: note.id,
            edit_sequence: self.frame.edit_sequence + 1,
            title: self.title.read(cx).value().to_string(),
            content: self.body.read(cx).value().to_string(),
            tags_input: if self.frame.editing_tags {
                self.tags.read(cx).value().to_string()
            } else {
                note.tags.join(", ")
            },
        };
        self.dispatch(command, window, cx);
    }
}

const NOTIFICATION_TIME: std::time::Duration = std::time::Duration::from_secs(3);

/// Moves focus to `enter` when an overlay opens and back where it was when the overlay closes.
fn move_focus(
    before: &mut Option<Option<FocusHandle>>,
    open: bool,
    enter: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    match (open, before.take()) {
        (true, None) => {
            *before = Some(window.focused(cx));
            enter.focus(window, cx);
        }
        (true, remembered) => *before = remembered,
        (false, Some(Some(previous))) => previous.focus(window, cx),
        (false, _) => {}
    }
}

fn window_width(window: &Window) -> f64 {
    f64::from(f32::from(window.viewport_size().width))
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top_bar = div()
            .h_flex()
            .gap_2()
            .p_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                Button::new("toggle-notes")
                    .icon(Glyph::Notes)
                    .label("Notes")
                    .ghost()
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::ToggleNavigation, window, cx);
                    })),
            )
            .child(
                Button::new("new-note")
                    .icon(Glyph::NewNote)
                    .label("New note")
                    .primary()
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::NewNote, window, cx);
                    })),
            )
            .child(div().flex_1().text_center().child("Nota"))
            .child(
                Button::new("open-settings")
                    .icon(Glyph::Settings)
                    .ghost()
                    .tooltip("Settings")
                    .accessibility_label("Settings")
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.set_panel(Some(Panel::Settings), window, cx);
                    })),
            );
        let backdrop = div()
            .id("drawer-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .bg(cx.theme().overlay)
            .on_click(cx.listener(|shell, _, window, cx| {
                shell.dispatch(Command::ToggleNavigation, window, cx);
            }));
        div()
            .relative()
            .v_flex()
            .size_full()
            .capture_key_down(cx.listener(Self::shortcut))
            .children(crate::client_title_bar(
                window,
                cx.listener(|shell, _, window, cx| {
                    if shell.flush_before_close(window, cx) {
                        window.remove_window();
                    }
                }),
            ))
            .child(top_bar)
            .child(
                div()
                    .relative()
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.editor(cx))
                    .when(self.frame.drawer_open, |main| {
                        main.child(backdrop).child(self.drawer(cx))
                    }),
            )
            .child(self.footer(cx))
            .children(self.notification(cx))
            .children(self.modal(cx))
    }
}
