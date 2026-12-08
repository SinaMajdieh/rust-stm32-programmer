use gpui_kit::{
    Context, EventEmitter, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, button::ButtonVariants},
    div,
};

use crate::components::{action_button::ActionButton, error_banner::error_banner};

pub enum GenerationFailEvent {
    BackToPrompt,
    Regenerate,
}

impl EventEmitter<GenerationFailEvent> for GenerationFailed {}

pub struct GenerationFailed {
    error: String,
}

impl GenerationFailed {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            error: "An unexpcted error occured during code generation.".to_string(),
        }
    }

    pub fn set_error(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.error = error.into();
        cx.notify();
    }
}

impl Render for GenerationFailed {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .size_full()
            .v_flex()
            .justify_start()
            .px_8()
            .py_12()
            .gap_8()
            // Header
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_start()
                    .gap_4()
                    .child(
                        Icon::new(IconName::CircleX)
                            .size_12()
                            .text_color(theme.colors.danger),
                    )
                    .child(
                        v_flex()
                            .items_start()
                            .justify_center()
                            .child(
                                div()
                                    .text_color(theme.colors.danger)
                                    .text_3xl()
                                    .child("Generation Failed"),
                            )
                            .child(
                                div()
                                    .text_color(theme.colors.muted_foreground)
                                    .text_center()
                                    .text_align(gpui_kit::TextAlign::Center)
                                    .child("There was an error while generating code"),
                            ),
                    ),
            )
            // Error message
            .child(error_banner("banner-error", self.error.clone()))
            // Recovery options
            .child(
                v_flex()
                    .items_stretch()
                    .justify_start()
                    .gap_3()
                    .child(div().text_3xl().child("What would you like to do?"))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_3()
                            // Regenerate
                            .child(
                                ActionButton::new("regenerate")
                                    .primary()
                                    .icon(Icon::new(IconName::RotateCcw).size_8())
                                    .title("Regenerate")
                                    .description("Try generating again with the current prompt")
                                    .description_color(theme.colors.muted)
                                    .gap_2()
                                    .w_full()
                                    .min_h_16()
                                    .px_4()
                                    .py_1()
                                    .rounded_xl()
                                    .on_click(cx.listener(|_this, _event, _window, cx| {
                                        cx.emit(GenerationFailEvent::Regenerate);
                                    })),
                            )
                            // Back to prompt
                            .child(
                                ActionButton::new("back-to-prompt")
                                    .icon(Icon::new(IconName::SquareSlash).size_8())
                                    .title("Back to prompt")
                                    .description(
                                        "Try chaging the propt or switching to a different model.",
                                    )
                                    .description_color(theme.colors.muted_foreground)
                                    .gap_2()
                                    .w_full()
                                    .min_h_16()
                                    .px_4()
                                    .py_1()
                                    .rounded_xl()
                                    .border_2()
                                    .border_color(theme.colors.border)
                                    .bg(theme.colors.secondary)
                                    .on_click(cx.listener(|_this, _event, _window, cx| {
                                        cx.emit(GenerationFailEvent::BackToPrompt);
                                    })),
                            ),
                    ),
            )
    }
}
