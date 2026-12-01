use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;
use nota_app::command::Command;
use nota_app::frame::FrameRecovery;

use super::Shell;

type Dismiss = fn(&mut Shell, &mut Window, &mut Context<Shell>);

impl Shell {
    /// The one modal that is open, if any. A confirmation wins over Storage
    /// Recovery, and Storage Recovery wins over the Backup panel.
    pub(super) fn modal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.frame.confirm.is_some() {
            self.confirmation(cx)
        } else if let Some(recovery) = self.frame.recovery.as_ref() {
            Some(self.recovery_panel(recovery, cx))
        } else if self.backup_open {
            Some(self.backup_panel(cx))
        } else {
            None
        }
    }

    pub(super) fn modal_is_open(&self) -> bool {
        self.frame.confirm.is_some() || self.frame.recovery.is_some() || self.backup_open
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
        let dismiss: Dismiss = |shell, window, cx| shell.set_backup_open(false, window, cx);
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
            .child(Label::new(self.frame.backup_health.clone()))
            .children(
                Some(self.frame.backup_detail.clone())
                    .filter(|detail| *detail != self.frame.backup_health)
                    .map(Label::new),
            )
            .child(actions)
            .child(
                div().h_flex().justify_end().child(
                    Button::new("close-backup")
                        .label("Close")
                        .track_focus(&self.modal_focus)
                        .on_click(
                            cx.listener(move |shell, _, window, cx| dismiss(shell, window, cx)),
                        ),
                ),
            );
        self.modal_frame("backup", dismiss, content, cx)
    }
}
