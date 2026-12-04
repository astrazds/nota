use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::*;
use gpui_kit::*;
use nota_app::app::NotificationTone;
use nota_app::command::Command;
use nota_app::frame::FrameRecovery;
use nota_app::{MARKDOWN_CHEATSHEET_SECTIONS, ThemePreference};

use super::{Panel, Shell};
use crate::theme::status_label;

const CLOSE_PANEL: Dismiss = |shell, window, cx| shell.set_panel(None, window, cx);

type Dismiss = fn(&mut Shell, &mut Window, &mut Context<Shell>);

impl Shell {
    /// The one modal that is open, if any. A confirmation wins over Storage
    /// Recovery, and Storage Recovery wins over a panel the user opened.
    pub(super) fn modal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.frame.confirm.is_some() {
            self.confirmation(cx)
        } else if let Some(recovery) = self.frame.recovery.as_ref() {
            Some(self.recovery_panel(recovery, cx))
        } else {
            self.panel.map(|panel| match panel {
                Panel::Backup => self.backup_panel(cx),
                Panel::Settings => self.settings_panel(cx),
                Panel::About => self.about_panel(cx),
            })
        }
    }

    pub(super) fn modal_is_open(&self) -> bool {
        self.frame.confirm.is_some() || self.frame.recovery.is_some() || self.panel.is_some()
    }

    /// Covers the window, keeps Tab inside the panel, and dismisses on Escape.
    fn modal_frame(
        &self,
        id: &'static str,
        dismiss: Dismiss,
        content: Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let panel = content
            .id(id)
            .v_flex()
            .gap_3()
            .p_4()
            .w(px(420.))
            .max_w_full()
            .rounded_lg()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .on_key_down(cx.listener(move |shell, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    dismiss(shell, window, cx);
                }
            }))
            .focus_trap(id, &self.dialog_focus);
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(cx.theme().overlay)
            .child(panel)
            .into_any_element()
    }

    /// The confirmation the `Session` is waiting on. Focus starts on Cancel.
    fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let prompt = self.frame.confirm.as_ref()?;
        let dismiss: Dismiss = |shell, window, cx| {
            shell.dispatch(Command::DismissConfirm, window, cx);
        };
        let buttons = div()
            .h_flex()
            .justify_end()
            .gap_2()
            .child(
                Button::new("confirm-cancel")
                    .label("Cancel")
                    .track_focus(&self.modal_focus)
                    .on_click(cx.listener(move |shell, _, window, cx| dismiss(shell, window, cx))),
            )
            .child(
                Button::new("confirm-accept")
                    .label(prompt.action.clone())
                    .danger()
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::AcceptConfirm, window, cx);
                    })),
            );
        let content = div()
            .child(Label::new(prompt.title.clone()).font_weight(FontWeight::SEMIBOLD))
            .child(Label::new(prompt.body.clone()))
            .child(buttons);
        Some(self.modal_frame("confirm", dismiss, content, cx))
    }

    /// Shown while the saved collection cannot be read. It has no dismiss: editing
    /// stays blocked until one action succeeds. Focus starts on the safest action.
    fn recovery_panel(&self, recovery: &FrameRecovery, cx: &mut Context<Self>) -> AnyElement {
        let restore_previous = Button::new("restore-previous")
            .label("Restore Previous Snapshot")
            .disabled(!recovery.can_restore_previous)
            .on_click(cx.listener(|shell, _, window, cx| {
                shell.dispatch(Command::RestorePrevious, window, cx);
            }));
        let restore_backup = Button::new("recovery-restore-backup")
            .label("Restore from backup")
            .on_click(cx.listener(|shell, _, window, cx| {
                shell.restore_backup(window, cx);
            }));
        let (restore_previous, restore_backup) = if recovery.can_restore_previous {
            (
                restore_previous.track_focus(&self.modal_focus),
                restore_backup,
            )
        } else {
            (
                restore_previous,
                restore_backup.track_focus(&self.modal_focus),
            )
        };
        let content = div()
            .child(
                Label::new("Nota could not read the saved collection")
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(Label::new(
                "Restore the Previous Snapshot, restore from a backup, or start empty. Editing stays blocked until you choose a path.",
            ))
            .child(Label::new(recovery.reason.clone()).text_sm())
            .child(
                div()
                    .v_flex()
                    .gap_2()
                    .child(restore_previous)
                    .child(restore_backup)
                    .child(
                        Button::new("start-empty")
                            .label("Start Empty")
                            .on_click(cx.listener(|shell, _, window, cx| {
                                shell.dispatch(Command::StartEmpty, window, cx);
                            })),
                    ),
            );
        self.modal_frame("recovery", |_, _, _| {}, content, cx)
    }

    /// Backup Health with the two file actions. Focus starts on Close.
    fn backup_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let actions = div()
            .v_flex()
            .gap_2()
            .child(
                Button::new("save-backup")
                    .label("Save backup")
                    .primary()
                    .on_click(cx.listener(|shell, _, window, cx| shell.save_backup(window, cx))),
            )
            .child(
                Button::new("restore-backup")
                    .label("Restore from backup")
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.restore_backup(window, cx);
                    })),
            );
        let content = div()
            .child(Label::new("Backup").font_weight(FontWeight::SEMIBOLD))
            .child(status_label(self.frame.backup_health.clone(), cx))
            .children(
                Some(self.frame.backup_detail.clone())
                    .filter(|detail| *detail != self.frame.backup_health)
                    .map(|detail| status_label(detail, cx)),
            )
            .child(actions)
            .child(self.close_button("close-backup", cx));
        self.modal_frame("backup", CLOSE_PANEL, content, cx)
    }

    /// Transient feedback for an operation. Assistive technology announces it.
    pub(super) fn notification(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let notification = self.frame.notification.as_ref()?;
        let theme = cx.theme();
        let accent = match notification.tone {
            NotificationTone::Error => theme.danger,
            NotificationTone::Success => theme.success,
            NotificationTone::Progress => theme.border,
        };
        Some(
            div()
                .absolute()
                .top(px(64.))
                .right_4()
                .h_flex()
                .gap_2()
                .p_2()
                .rounded_lg()
                .border_1()
                .border_color(accent)
                .bg(theme.background)
                .child(LiveRegion::new(
                    "notification",
                    notification.message.clone(),
                ))
                .child(
                    Button::new("dismiss-notification")
                        .label("Dismiss")
                        .ghost()
                        .on_click(cx.listener(|shell, _, window, cx| {
                            shell.dismiss_notification(window, cx);
                        })),
                ),
        )
    }

    fn close_button(&self, id: &'static str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().h_flex().justify_end().child(
            Button::new(id)
                .label("Close")
                .track_focus(&self.modal_focus)
                .on_click(cx.listener(|shell, _, window, cx| CLOSE_PANEL(shell, window, cx))),
        )
    }

    /// Theme controls and the Markdown syntax that Preview renders.
    fn settings_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = |id: &'static str, label: &'static str, theme: ThemePreference| {
            Button::new(id)
                .label(label)
                .ghost()
                .selected(self.frame.theme == theme)
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.dispatch(Command::SetTheme { theme }, window, cx);
                }))
        };
        let themes = div()
            .h_flex()
            .gap_1()
            .child(theme("theme-light", "Light", ThemePreference::Light))
            .child(theme("theme-dark", "Dark", ThemePreference::Dark))
            .child(theme("theme-system", "System", ThemePreference::System));
        let syntax = MARKDOWN_CHEATSHEET_SECTIONS.iter().map(|section| {
            div()
                .v_flex()
                .child(Label::new(section.title).font_weight(FontWeight::SEMIBOLD))
                .children(section.items.iter().map(|item| Label::new(*item).text_sm()))
        });
        let content = div()
            .child(Label::new("Settings").font_weight(FontWeight::SEMIBOLD))
            .child(Label::new("Theme"))
            .child(themes)
            .child(Label::new("Markdown syntax"))
            .child(Label::new("Syntax Nota renders in Preview.").text_sm())
            .children(syntax)
            .child(self.close_button("close-settings", cx));
        self.modal_frame("settings", CLOSE_PANEL, content, cx)
    }

    /// Product and storage details for support.
    fn about_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let field = |name: &'static str, value: String| {
            div()
                .v_flex()
                .child(Label::new(name).text_sm())
                .child(status_label(value, cx))
        };
        let content = div()
            .child(Label::new("About Nota").font_weight(FontWeight::SEMIBOLD))
            .child(Label::new(concat!("Nota ", env!("CARGO_PKG_VERSION"))))
            .child(field(
                "Storage",
                self.frame.data_directory.display().to_string(),
            ))
            .child(field("Backup Health", self.frame.backup_health.clone()))
            .child(field("Recovery", self.frame.quarantine.clone()))
            .child(self.close_button("close-about", cx));
        self.modal_frame("about", CLOSE_PANEL, content, cx)
    }
}
