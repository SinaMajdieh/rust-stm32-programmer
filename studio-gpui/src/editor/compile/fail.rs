use gpui_kit::{
    Context, EventEmitter, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, button::ButtonVariants},
    div,
};

use crate::components::{action_button::ActionButton, error_banner::error_banner};

pub enum BuildFailEvent {
    Rebuild,
    EditCode,
    FixWithAi(String),
}

pub struct BuildFailed {
    error: String,
}

impl EventEmitter<BuildFailEvent> for BuildFailed {}

impl BuildFailed {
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

impl Render for BuildFailed {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        div()
            .size_full()
            .v_flex()
            .justify_start()
            .px_8()
            .py_12()
            .gap_4()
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
                                    .text_3xl()
                                    .text_color(theme.colors.danger)
                                    .child("Build Failed"),
                            )
                            .child(
                                div()
                                    .text_color(theme.colors.muted_foreground)
                                    .text_center()
                                    .text_align(gpui_kit::TextAlign::Center)
                                    .child("There was an error while compiling your project"),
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
                            // Fix with AI
                            .child(
                                ActionButton::new("fix-with-ai")
                                    .primary()
                                    .icon(Icon::new(IconName::Sparkles).size_8())
                                    .title("Fix with AI")
                                    .description(
                                        "Send the error and context to the model to fix the issue",
                                    )
                                    .description_color(theme.colors.muted)
                                    .gap_2()
                                    .w_full()
                                    .min_h_16()
                                    .px_4()
                                    .py_1()
                                    .rounded_xl()
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        cx.emit(BuildFailEvent::FixWithAi(this.error.to_owned()));
                                    })),
                            )
                            // Rebuild
                            .child(
                                ActionButton::new("rebuild")
                                    .icon(Icon::new(IconName::Hammer).size_8())
                                    .title("Rebuild")
                                    .description("Try compiling again with the current files")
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
                                        cx.emit(BuildFailEvent::Rebuild);
                                    })),
                            )
                            // Edit code
                            .child(
                                ActionButton::new("edit-code")
                                    .icon(Icon::new(IconName::SquarePen).size_8())
                                    .title("Edit Code")
                                    .description("Open the files in the explorer")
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
                                        cx.emit(BuildFailEvent::EditCode);
                                    })),
                            ),
                    ),
            )
    }
}
