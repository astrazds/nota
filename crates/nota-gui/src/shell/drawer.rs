use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use nota_app::command::Command;

use super::{Panel, Shell};
use crate::theme::Glyph;

impl Shell {
    pub(super) fn drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = &self.frame;
        let filters = div()
            .h_flex()
            .flex_wrap()
            .gap_1()
            .child(
                Button::new("filter-all")
                    .label("All notes")
                    .ghost()
                    .selected(!frame.pinned_only)
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::FilterPinned { pinned: false }, window, cx);
                    })),
            )
            .child(
                Button::new("filter-pinned")
                    .label("Pinned")
                    .ghost()
                    .selected(frame.pinned_only)
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::FilterPinned { pinned: true }, window, cx);
                    })),
            )
            .children(frame.active_tag.as_ref().map(|tag| {
                Button::new("clear-tag-filter")
                    .label(format!("Clear {tag} filter"))
                    .ghost()
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::FilterTag { tag: None }, window, cx);
                    }))
            }));
        let tag_cleanup = frame.tag_cleanup.as_ref().map(|prompt| {
            div()
                .v_flex()
                .gap_1()
                .child(prompt.title.clone())
                .child(div().text_sm().child(prompt.body.clone()))
                .child(
                    Button::new("apply-tag-cleanup")
                        .label(prompt.action.clone())
                        .on_click(cx.listener(|shell, _, window, cx| {
                            shell.dispatch(Command::ApplyTagCleanup, window, cx);
                        })),
                )
        });
        let rows = frame.rows.iter().map(|row| {
            let id = row.id;
            let open = gpui_kit::base::Button::new(SharedString::from(format!("note-{id}")))
                .accessibility_label(row.title.clone())
                .flex_1()
                .min_w_0()
                .flex_col()
                .items_stretch()
                // Button sets a line height of 1. The row keeps the default.
                .line_height(phi())
                .p_3()
                .focus_visible(|style| {
                    style.shadow(vec![BoxShadow {
                        color: cx.theme().ring,
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(2.),
                        inset: true,
                    }])
                })
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(row.title.clone()),
                )
                .child(div().text_sm().child(row.preview.clone()))
                .child(
                    div()
                        .h_flex()
                        .gap_2()
                        .text_xs()
                        .child(row.date.clone())
                        .when(row.is_pinned, |meta| meta.child("Pinned")),
                )
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::SelectNote { id }, window, cx);
                }));
            let (pin_glyph, pin_verb) = if row.is_pinned {
                (Glyph::Unpin, "Unpin")
            } else {
                (Glyph::Pin, "Pin")
            };
            let actions = div()
                .h_flex()
                .flex_none()
                .gap_1()
                .pr_2()
                .child(
                    Button::new(SharedString::from(format!("pin-note-{id}")))
                        .icon(pin_glyph)
                        .ghost()
                        .tooltip(format!("{pin_verb} note"))
                        .accessibility_label(format!("{pin_verb} {}", row.title))
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.dispatch(Command::TogglePin { id }, window, cx);
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("delete-note-{id}")))
                        .icon(Glyph::Delete)
                        .ghost()
                        .tooltip("Move to recently deleted")
                        .accessibility_label(format!("Move {} to recently deleted", row.title))
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.dispatch(Command::AskDelete { id }, window, cx);
                        })),
                );
            div()
                .h_flex()
                // The bar marks the selected Note without relying on color alone.
                // Every row reserves its width, so the text does not shift.
                .border_l_4()
                .border_color(transparent_black())
                .when(self.loaded == Some(id), |row| {
                    row.bg(cx.theme().accent).border_color(cx.theme().ring)
                })
                .child(open)
                .child(actions)
        });
        let deleted = frame.recently_deleted.iter().map(|note| {
            let id = note.id;
            div()
                .h_flex()
                .gap_1()
                .p_3()
                .child(div().flex_1().min_w_0().child(note.title.clone()))
                .child(
                    Button::new(SharedString::from(format!("restore-{id}")))
                        .label("Restore")
                        .ghost()
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.dispatch(Command::RestoreNote { id }, window, cx);
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("delete-{id}")))
                        .label("Delete")
                        .danger()
                        .on_click(cx.listener(move |shell, _, window, cx| {
                            shell.dispatch(Command::AskPermanentDelete { id }, window, cx);
                        })),
                )
        });
        let recently_deleted = div()
            .v_flex()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                div().p_3().child(
                    Button::new("toggle-recently-deleted")
                        .label(format!(
                            "Recently deleted ({})",
                            frame.recently_deleted.len()
                        ))
                        .ghost()
                        .selected(self.deleted_open)
                        .on_click(cx.listener(|shell, _, _, cx| {
                            shell.deleted_open = !shell.deleted_open;
                            cx.notify();
                        })),
                ),
            )
            .when(self.deleted_open, |section| {
                section
                    .children(deleted)
                    .when(!frame.recently_deleted.is_empty(), |section| {
                        section.child(
                            div().p_3().child(
                                Button::new("clear-recently-deleted")
                                    .label("Clear All")
                                    .danger()
                                    .on_click(cx.listener(|shell, _, window, cx| {
                                        shell.dispatch(Command::AskClearDeleted, window, cx);
                                    })),
                            ),
                        )
                    })
            });
        div()
            .id("notes-drawer")
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .v_flex()
            .map(|drawer| {
                if frame.layout.drawer_fills_width {
                    drawer.w_full()
                } else {
                    drawer.w(px(320.))
                }
            })
            .occlude()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().sidebar)
            .on_key_down(cx.listener(|shell, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    shell.dispatch(Command::ToggleNavigation, window, cx);
                }
            }))
            .child(
                div()
                    .v_flex()
                    .gap_2()
                    .p_3()
                    .child(Input::new(&self.search).id("search").aria_label("Search"))
                    .child(filters)
                    .children(tag_cleanup)
                    .child(frame.list_title.clone())
                    .when(frame.rows.is_empty(), |header| {
                        header.child(div().text_sm().child(frame.list_body.clone()))
                    }),
            )
            .children(rows)
            .child(recently_deleted)
            .child(
                div()
                    .h_flex()
                    .gap_2()
                    .p_3()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(Button::new("open-backup").label("Backup").ghost().on_click(
                        cx.listener(|shell, _, window, cx| {
                            shell.set_panel(Some(Panel::Backup), window, cx)
                        }),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .child(Label::new(frame.backup_health.clone())),
                    )
                    .child(
                        Button::new("open-about")
                            .label("About Nota")
                            .ghost()
                            .on_click(cx.listener(|shell, _, window, cx| {
                                shell.set_panel(Some(Panel::About), window, cx);
                            })),
                    ),
            )
            .test_support()
            .focus_trap("notes-drawer-trap", &self.drawer_focus)
    }
}
