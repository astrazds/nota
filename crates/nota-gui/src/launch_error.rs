use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::*;
use gpui_kit::*;

/// Says why Nota could not open. The Windows release build has no console, so this
/// window is the only place a launch error can reach the user.
pub struct LaunchError {
    message: SharedString,
}

impl Render for LaunchError {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div()
            .flex_1()
            .min_h_0()
            .v_flex()
            .gap_3()
            .p_4()
            .child(Label::new("Nota could not open").font_weight(FontWeight::SEMIBOLD))
            // A long operating-system error scrolls here, so it cannot push Close out of
            // the fixed-size window.
            .child(
                div()
                    .id("launch-error-message")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(Label::new(self.message.clone())),
            )
            .child(
                div().h_flex().justify_end().child(
                    Button::new("launch-error-close")
                        .label("Close")
                        .primary()
                        .on_click(|_, window, _| window.remove_window()),
                ),
            );
        div()
            .size_full()
            .v_flex()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .children(crate::client_title_bar(window, |_, window, _| {
                window.remove_window()
            }))
            .child(body)
    }
}

pub fn open(message: String, cx: &mut App) -> Result<AnyWindowHandle> {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(420.), px(280.)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some("Nota".into()),
            ..Default::default()
        }),
        app_id: Some(nota_app::APPLICATION_ID.into()),
        ..Default::default()
    };
    let (window, _) = gpui_kit::open_window(options, cx, |window, cx| {
        crate::theme::apply(window.appearance().into(), window, cx);
        cx.new(|_| LaunchError {
            message: message.into(),
        })
    })?;
    Ok(window)
}
