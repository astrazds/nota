use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;
use nota_app::command::Command;

use super::Shell;

impl Shell {
    /// The confirmation the `Session` is waiting on. It covers the window, keeps
    /// Tab inside the dialog, and closes on Escape. Focus starts on Cancel.
    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let prompt = self.frame.confirm.as_ref()?;
        let buttons = div()
            .h_flex()
            .justify_end()
            .gap_2()
            .child(
                Button::new("confirm-cancel")
                    .label("Cancel")
                    .track_focus(&self.cancel_focus)
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::DismissConfirm, window, cx);
                    })),
            )
            .child(
                Button::new("confirm-accept")
                    .label(prompt.action.clone())
                    .danger()
                    .on_click(cx.listener(|shell, _, window, cx| {
                        shell.dispatch(Command::AcceptConfirm, window, cx);
                    })),
            );
        let dialog = div()
            .id("confirm")
            .v_flex()
            .gap_3()
            .p_4()
            .w(px(420.))
            .max_w_full()
            .rounded_lg()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .on_key_down(cx.listener(|shell, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    shell.dispatch(Command::DismissConfirm, window, cx);
                }
            }))
            .child(Label::new(prompt.title.clone()).font_weight(FontWeight::SEMIBOLD))
            .child(Label::new(prompt.body.clone()))
            .child(buttons)
            .test_support()
            .focus_trap("confirm-trap", &self.dialog_focus);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(cx.theme().overlay)
                .child(dialog),
        )
    }
}
