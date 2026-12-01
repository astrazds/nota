use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::text::{MarkdownExtensions, TextView};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use nota_app::command::{Command, Effect};
use nota_app::preview::external_navigation_target;
use nota_app::session::{Session, SessionError, SessionOptions};
use nota_app::{Axis, EditorViewMode, Frame, MarkdownCommand, Note, preview_markdown};
use uuid::Uuid;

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

/// The root view. `dispatch` is the only path into the `Session`.
pub struct Shell {
    session: Session,
    frame: Frame,
    loaded: Option<Uuid>,
    title: Entity<InputState>,
    body: Entity<TextareaState>,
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
        let subscriptions = vec![
            cx.subscribe_in(&title, window, Self::editor_changed),
            cx.subscribe_in(&body, window, Self::editor_changed),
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

    pub fn dispatch(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        self.apply(command, window, cx);
    }

    fn apply(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Effect> {
        let applied = self.session.apply(command);
        self.error = applied
            .as_ref()
            .err()
            .map(|error| error.message.clone().into());
        self.painted(window, cx);
        applied.ok()
    }

    /// Formats the body selection as one undo step and keeps the caret in the editor.
    fn format(&mut self, kind: MarkdownCommand, window: &mut Window, cx: &mut Context<Self>) {
        let selection = self.body.read(cx).selected_range();
        let command = Command::Format {
            content: self.body.read(cx).value().to_string(),
            start: selection.start,
            end: selection.end,
            kind,
        };
        let Some(Effect::Edit(edit)) = self.apply(command, window, cx) else {
            return;
        };
        // `set_value` would clear the undo history, so only the selection is replaced.
        let formatted = edit.content[selection.start..edit.caret_byte].to_string();
        self.body.update(cx, |body, cx| {
            body.replace(formatted, window, cx);
            body.focus(window, cx);
        });
        self.push_edit(window, cx);
    }

    /// Returns whether the window may close. A failed flush keeps it open for a retry.
    pub fn flush_before_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let flushed = self.session.flush();
        self.error = flushed
            .as_ref()
            .err()
            .map(|error| error.message.clone().into());
        self.painted(window, cx);
        flushed.is_ok()
    }

    fn painted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.frame = self.session.frame();
        let selected = self.frame.selected_note.as_ref();
        if selected.map(|note| note.id) != self.loaded {
            self.loaded = selected.map(|note| note.id);
            let (title, content) = selected
                .map(|note| (note.title.clone(), note.content.clone()))
                .unwrap_or_default();
            self.title
                .update(cx, |state, cx| state.set_value(title, window, cx));
            self.body
                .update(cx, |state, cx| state.set_value(content, window, cx));
        }
        cx.notify();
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

    fn push_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(note) = self.frame.selected_note.as_ref() else {
            return;
        };
        let command = Command::EditNote {
            id: note.id,
            edit_sequence: self.frame.edit_sequence + 1,
            title: self.title.read(cx).value().to_string(),
            content: self.body.read(cx).value().to_string(),
            tags_input: note.tags.join(", "),
        };
        self.dispatch(command, window, cx);
    }

    fn note_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.frame.rows.iter().map(|row| {
            let id = row.id;
            div()
                .id(SharedString::from(format!("note-{id}")))
                .v_flex()
                .p_3()
                .when(self.loaded == Some(id), |row| row.bg(cx.theme().accent))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(row.title.clone()),
                )
                .child(div().text_sm().child(row.preview.clone()))
                .child(div().text_xs().child(row.date.clone()))
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::SelectNote { id }, window, cx);
                }))
                .test_support()
        });
        div()
            .id("note-list")
            .v_flex()
            .w(px(320.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(cx.theme().border)
            .child(div().p_3().child(self.frame.list_title.clone()))
            .children(rows)
    }

    fn editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(note) = self.frame.selected_note.as_ref() else {
            return div()
                .flex_1()
                .p_4()
                .child(self.frame.list_body.clone())
                .into_any_element();
        };
        let layout = &self.frame.layout;
        let split = layout.show_writing && layout.show_preview;
        let stacked = split && layout.axis == Axis::Vertical;
        let writing = layout.show_writing.then(|| {
            div()
                .id("note-body")
                .flex_1()
                .min_w_0()
                .min_h(px(if stacked {
                    layout.editor_min_height_px as f32
                } else {
                    0.
                }))
                .child(Textarea::new(&self.body).aria_label("Note body").h_full())
                .test_support()
        });
        let preview = layout.show_preview.then(|| {
            div()
                .id("note-preview")
                .flex_1()
                .min_w_0()
                .min_h(px(if stacked {
                    layout.preview_min_height_px as f32
                } else {
                    0.
                }))
                .overflow_y_scroll()
                .child(preview(note))
                .test_support()
        });
        let formatting = layout.show_writing.then(|| {
            div()
                .h_flex()
                .flex_wrap()
                .gap_1()
                .w_full()
                .max_w(READING_MEASURE)
                .mx_auto()
                .children(FORMATTING.map(|(id, label, kind)| {
                    Button::new(id).label(label).on_click(cx.listener(
                        move |shell, _, window, cx| {
                            shell.format(kind, window, cx);
                        },
                    ))
                }))
        });
        let panes = div()
            .id("note-panes")
            .flex()
            .flex_1()
            .min_h_0()
            .gap(px(layout.split_gap_px as f32))
            .when(stacked, |panes| panes.flex_col().overflow_y_scroll())
            .when(!split, |panes| {
                panes.w_full().max_w(READING_MEASURE).mx_auto()
            })
            .children(writing)
            .children(preview);
        div()
            .v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_3()
            .p_4()
            .child(
                div().w_full().max_w(READING_MEASURE).mx_auto().child(
                    Input::new(&self.title)
                        .id("note-title")
                        .aria_label("Note Title"),
                ),
            )
            .children(formatting)
            .child(panes)
            .into_any_element()
    }

    fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode_button =
            |id: &'static str, label: &'static str, mode: EditorViewMode, name: &str| {
                Button::new(id)
                    .label(label)
                    .selected(self.frame.view_mode == name)
                    .on_click(cx.listener(move |shell, _, window, cx| {
                        shell.dispatch(Command::SetViewMode { mode }, window, cx);
                    }))
            };
        let words = self
            .frame
            .selected_note
            .as_ref()
            .map(|note| format!("{} words", note.word_count()));
        div()
            .h_flex()
            .gap_3()
            .p_2()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(div().flex_1().children(words))
            .when(self.frame.selected_note.is_some(), |footer| {
                footer
                    .child(mode_button(
                        "mode-write",
                        "Write",
                        EditorViewMode::Write,
                        "write",
                    ))
                    .child(mode_button(
                        "mode-preview",
                        "Preview",
                        EditorViewMode::Preview,
                        "preview",
                    ))
                    .child(mode_button(
                        "mode-split",
                        "Split",
                        EditorViewMode::Split,
                        "split",
                    ))
            })
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .justify_end()
                    .gap_3()
                    .children(self.error.clone())
                    .child(self.frame.save_status.clone()),
            )
    }
}

const READING_MEASURE: Pixels = px(600.);

const FORMATTING: [(&str, &str, MarkdownCommand); 8] = [
    ("format-bold", "Bold", MarkdownCommand::Bold),
    ("format-italic", "Italic", MarkdownCommand::Italic),
    ("format-heading", "Heading", MarkdownCommand::Heading),
    (
        "format-bullet-list",
        "Bullet list",
        MarkdownCommand::BulletList,
    ),
    ("format-link", "Link", MarkdownCommand::Link),
    (
        "format-strikethrough",
        "Strikethrough",
        MarkdownCommand::Strikethrough,
    ),
    ("format-task-list", "Task list", MarkdownCommand::TaskList),
    ("format-table", "Insert table", MarkdownCommand::Table),
];

/// Renders the Note body. Raw HTML shows as text, and a link opens only on a
/// click and only when `external_navigation_target` allows its scheme.
fn preview(note: &Note) -> impl IntoElement {
    let id = SharedString::from(format!("preview-{}", note.id));
    let source = preview_markdown(&note.title, &note.content).to_string();
    TextView::markdown(id, source)
        .markdown_extensions(MarkdownExtensions::default().raw_html(false))
        .on_link_click(|url, _, _, cx| {
            if let Some(target) = external_navigation_target(url, true) {
                cx.open_url(target.as_str());
            }
        })
}

fn window_width(window: &Window) -> f64 {
    f64::from(f32::from(window.viewport_size().width))
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top_bar = div()
            .h_flex()
            .gap_2()
            .p_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                Button::new("toggle-notes")
                    .label("Notes")
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::ToggleNavigation, window, cx);
                    })),
            )
            .child(
                Button::new("new-note")
                    .label("New note")
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::NewNote, window, cx);
                    })),
            )
            .child(div().flex_1().text_center().child("Nota"));
        div()
            .v_flex()
            .size_full()
            .child(top_bar)
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .when(self.frame.drawer_open, |main| {
                        main.child(self.note_list(cx))
                    })
                    .child(self.editor(cx)),
            )
            .child(self.footer(cx))
    }
}
