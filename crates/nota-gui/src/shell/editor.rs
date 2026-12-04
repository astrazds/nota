use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::label::Label;
use gpui_kit::component::text::{MarkdownExtensions, TextView};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use nota_app::app::SaveStatus;
use nota_app::command::Command;
use nota_app::preview::external_navigation_target;
use nota_app::{Axis, EditorViewMode, MarkdownCommand, Note, preview_markdown};

use super::Shell;
use crate::theme::{CODE_FONT, Glyph, READING_FONT, status_label};

impl Shell {
    pub(super) fn editor(&self, cx: &mut Context<Self>) -> AnyElement {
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
        let preview_size = match (split, layout.title_px < 39.0) {
            (false, _) => px(18.),
            (true, false) => px(15.),
            (true, true) => px(14.),
        };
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
                .child(
                    Textarea::new(&self.body)
                        .aria_label("Note body")
                        .appearance(false)
                        .font_family(if split { CODE_FONT } else { READING_FONT })
                        .text_size(px(layout.body_px as f32))
                        .h_full(),
                )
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
                .child(
                    div()
                        .pl(px(layout.preview_insets.start as f32))
                        .pt(px(layout.preview_insets.top as f32))
                        .child(preview(note, preview_size)),
                )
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
                .children(FORMATTING.map(|(id, label, icon, kind)| {
                    Button::new(id)
                        .icon(icon)
                        .ghost()
                        .tooltip(label)
                        .accessibility_label(label)
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.format(kind, window, cx);
                        }))
                }))
        });
        let insets = layout.writing_insets;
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
            .pt(px(insets.top as f32))
            .pb(px(insets.bottom as f32))
            .pl(px(insets.start as f32))
            .pr(px(insets.end as f32))
            .child(
                div().w_full().max_w(READING_MEASURE).mx_auto().child(
                    Input::new(&self.title)
                        .id("note-title")
                        .aria_label("Note Title")
                        .appearance(false)
                        .px_0()
                        .font_family(READING_FONT)
                        .text_size(px(layout.title_px as f32))
                        .line_height(px(layout.title_px as f32 * 1.3))
                        .h(px(layout.title_px as f32 * 1.6)),
                ),
            )
            .child(self.metadata(note, cx))
            .children(formatting)
            .child(panes)
            .into_any_element()
    }

    /// Tags, the modification date, and the Note Actions for pinning and Tag editing.
    fn metadata(&self, note: &Note, cx: &mut Context<Self>) -> impl IntoElement {
        let id = note.id;
        let pin_label = if note.is_pinned {
            "Unpin note"
        } else {
            "Pin note"
        };
        let row = div()
            .h_flex()
            .flex_wrap()
            .gap_1()
            .w_full()
            .max_w(READING_MEASURE)
            .mx_auto();
        if self.frame.editing_tags {
            let suggestion = self
                .session
                .tag_suggestion_labels(&self.tags.read(cx).value())
                .into_iter()
                .next();
            return row
                .child(
                    div()
                        .flex_1()
                        .child(Input::new(&self.tags).id("note-tags").aria_label("Tags")),
                )
                .children(suggestion.map(|completed| {
                    Button::new("accept-tag-suggestion")
                        .label(completed)
                        .ghost()
                        .on_click(cx.listener(|shell, _, window, cx| {
                            shell.accept_tag_suggestion(window, cx);
                        }))
                }))
                .child(
                    Button::new("finish-tags")
                        .label("Done")
                        .ghost()
                        .on_click(cx.listener(|shell, _, window, cx| {
                            shell.dispatch(Command::FinishEditTags, window, cx);
                        })),
                );
        }
        row.children(note.tags.iter().map(|tag| {
            let filter = tag.clone();
            Button::new(SharedString::from(format!("tag-{tag}")))
                .label(tag.clone())
                .link()
                .on_click(cx.listener(move |shell, _, window, cx| {
                    let tag = Some(filter.clone());
                    shell.dispatch(Command::FilterTag { tag }, window, cx);
                }))
        }))
        .child(
            Button::new("edit-tags")
                .label("Edit tags")
                .ghost()
                .on_click(cx.listener(|shell, _, window, cx| {
                    shell.dispatch(Command::StartEditTags, window, cx);
                })),
        )
        .child(
            div()
                .flex_1()
                .child(status_label(note.display_date(), cx).id("note-date")),
        )
        .child(
            Button::new("delete-note")
                .icon(Glyph::Delete)
                .ghost()
                .tooltip("Move to recently deleted")
                .accessibility_label("Move to recently deleted")
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::AskDelete { id }, window, cx);
                })),
        )
        .child(
            Button::new("toggle-pin")
                .icon(if note.is_pinned {
                    Glyph::Unpin
                } else {
                    Glyph::Pin
                })
                .ghost()
                .tooltip(pin_label)
                .accessibility_label(pin_label)
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::TogglePin { id }, window, cx);
                })),
        )
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode_button = |id: &'static str, label: &'static str, mode: EditorViewMode| {
            Button::new(id)
                .label(label)
                .ghost()
                .selected(self.frame.view_mode == mode)
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::SetViewMode { mode }, window, cx);
                }))
        };
        let words = self
            .frame
            .selected_note
            .as_ref()
            .map(|note| match note.word_count() {
                1 => "1 word".to_string(),
                count => format!("{count} words"),
            })
            .map(|words| status_label(words, cx).id("word-count"));
        div()
            .h_flex()
            .gap_3()
            .p_2()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(div().flex_1().children(words))
            .when(self.frame.selected_note.is_some(), |footer| {
                footer
                    .child(mode_button("mode-write", "Write", EditorViewMode::Write))
                    .child(mode_button(
                        "mode-preview",
                        "Preview",
                        EditorViewMode::Preview,
                    ))
                    .child(mode_button("mode-split", "Split", EditorViewMode::Split))
            })
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .justify_end()
                    .gap_3()
                    .child(
                        div()
                            .id("shell-error")
                            .children(self.error.clone().map(Label::new)),
                    )
                    .child(
                        status_label(
                            match self.frame.save_status {
                                SaveStatus::Saved => "saved",
                                SaveStatus::Saving => "saving",
                                SaveStatus::Failed => "failed",
                            },
                            cx,
                        )
                        .id("save-status")
                        // A failed save keeps the ink color.
                        .when(self.frame.save_status == SaveStatus::Failed, |label| {
                            label.text_color(cx.theme().foreground)
                        }),
                    ),
            )
    }
}

const READING_MEASURE: Pixels = px(600.);

/// Element id, accessible name, icon, and command of each Formatting Tool.
const FORMATTING: [(&str, &str, Glyph, MarkdownCommand); 8] = [
    ("format-bold", "Bold", Glyph::Bold, MarkdownCommand::Bold),
    (
        "format-italic",
        "Italic",
        Glyph::Italic,
        MarkdownCommand::Italic,
    ),
    (
        "format-heading",
        "Heading",
        Glyph::Heading,
        MarkdownCommand::Heading,
    ),
    (
        "format-bullet-list",
        "Bullet list",
        Glyph::BulletList,
        MarkdownCommand::BulletList,
    ),
    ("format-link", "Link", Glyph::Link, MarkdownCommand::Link),
    (
        "format-strikethrough",
        "Strikethrough",
        Glyph::Strikethrough,
        MarkdownCommand::Strikethrough,
    ),
    (
        "format-task-list",
        "Task list",
        Glyph::TaskList,
        MarkdownCommand::TaskList,
    ),
    (
        "format-table",
        "Insert table",
        Glyph::Table,
        MarkdownCommand::Table,
    ),
];

/// Renders the Note body. Raw HTML shows as text, and a link opens only on a
/// click and only when `external_navigation_target` allows its scheme.
fn preview(note: &Note, size: Pixels) -> impl IntoElement {
    let id = SharedString::from(format!("preview-{}", note.id));
    let source = preview_markdown(&note.title, &note.content).to_string();
    TextView::markdown(id, source)
        .font_family(READING_FONT)
        .text_size(size)
        .line_height(relative(1.9))
        .markdown_extensions(MarkdownExtensions::default().raw_html(false))
        .on_link_click(|url, _, _, cx| {
            if let Some(target) = external_navigation_target(url) {
                cx.open_url(target.as_str());
            }
        })
}
