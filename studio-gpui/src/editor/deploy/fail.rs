use gpui_kit::{
    Context, EventEmitter, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, button::ButtonVariants},
    div,
};

use crate::components::{action_button::ActionButton, error_banner::error_banner};

pub enum DeployFailEvent {
    Retry,
}

pub struct DeployFail {
    error: String,
}

impl EventEmitter<DeployFailEvent> for DeployFail {}

impl DeployFail {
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

impl Render for DeployFail {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl IntoElement {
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
                                    .child("Deployment Failed"),
                            )
                            .child(
                                div()
                                    .text_color(theme.colors.muted_foreground)
                                    .text_center()
                                    .text_align(gpui_kit::TextAlign::Center)
                                    .child("The firmware was built successfully, but could not be programmed."),
                            ),
                    ),
            )
            // Error message
            .child(
                error_banner(
                    "banner-error",
                    self.error.clone(),
                ),
            )
            .child(
                v_flex()
                    .items_stretch()
                    .justify_start()
                    .gap_3()
                    .child(div().text_3xl().child("Try these steps:"))
                    .child(
                        v_flex()
                            .w_full()
                            .gap_3()
                            .child(
                                h_flex()
                                    .justify_start()
                                    .items_center()
                                    .gap_2()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(Icon::new(IconName::CircleSmall))
                                    .child("Check USB cable and ST-LINK is detected")
                            ).child(
                                h_flex()
                                    .justify_start()
                                    .items_center()
                                    .gap_2()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(Icon::new(IconName::CircleSmall))
                                    .child("Make sure the board is powered")
                            ).child(
                                h_flex()
                                    .justify_start()
                                    .items_center()
                                    .gap_2()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(Icon::new(IconName::CircleSmall))
                                    .child("Try a different USB port")
                            )
                    )
            )
            .child(
                h_flex()
                    .items_stretch()
                    .justify_between()
                    .flex_wrap()
                    .gap_4()
                    .min_h_16()
                    .child(
                        ActionButton::new("retry")
                            .primary()
                            .icon(Icon::new(IconName::RotateCw).size_8())
                            .title("Retry Deploying")
                            .description(
                                "Try deploying again with the current files",
                            )
                            .description_color(theme.colors.muted)
                            .gap_2()
                            .w_full()
                            .min_h_16()
                            .px_4()
                            .py_1()
                            .rounded_xl()
                            .on_click(cx.listener(|_this, _event, _window, cx| {
                                cx.emit(DeployFailEvent::Retry);
                            })),
                    )

            )
    }
}
