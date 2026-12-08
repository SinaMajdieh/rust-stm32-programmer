use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, v_flex},
    component::{ActiveTheme, Colorize, Icon},
    div,
};

use crate::components::workflow_stepper::{WorkflowStage, WorkflowStepper};

pub struct DeploySuccess;

impl DeploySuccess {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for DeploySuccess {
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
            .gap_8()
            // Header
            .child(
                v_flex()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(
                        div().child(
                            Icon::new(IconName::CircleCheckBig)
                                .size_12()
                                .text_color(theme.colors.success),
                        ),
                    )
                    .child(div().text_3xl().child("Deployment successful!"))
                    .child(
                        div()
                            .text_color(theme.colors.muted_foreground)
                            .text_center()
                            .text_align(gpui_kit::TextAlign::Center)
                            .child("Your firmware has been programmed and verified."),
                    ),
            )
            .child(
                div()
                    .p_8()
                    .bg(theme.colors.secondary.darken(0.25))
                    .border_color(theme.colors.border)
                    .border_1()
                    .rounded_md()
                    .child(
                        WorkflowStepper::new("workflow-stepper")
                            .stage(WorkflowStage::Done)
                            .done_description("Project has been deployed"),
                    ),
            )
    }
}
