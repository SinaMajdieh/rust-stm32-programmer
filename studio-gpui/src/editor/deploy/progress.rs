use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, Sizable, progress::Progress},
    div,
    prelude::FluentBuilder,
};

use crate::components::status_marker::{self, StageStatus};

#[repr(u8)]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeployStep {
    #[default]
    Preparing,
    Deploying,
    Saving,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct DeployProgress {
    progress: f32,
    current_step: DeployStep,
}

impl DeployProgress {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            progress: -1.,
            current_step: DeployStep::Preparing,
        }
    }
    pub fn set_step(&mut self, step: DeployStep, cx: &mut Context<Self>) {
        self.current_step = step;
        cx.notify();
    }

    fn status(&self, step: DeployStep) -> StageStatus {
        match step.cmp(&self.current_step) {
            std::cmp::Ordering::Less => StageStatus::Succeeded,
            std::cmp::Ordering::Equal => StageStatus::Running,
            std::cmp::Ordering::Greater => StageStatus::Waiting,
        }
    }
}

impl Render for DeployProgress {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .v_flex()
            .justify_start()
            .border_1()
            .border_color(theme.colors.border)
            .rounded_md()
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
                    .child(div().child(Icon::new(IconName::Microchip).size_12()))
                    .child(
                        v_flex()
                            .items_start()
                            .justify_center()
                            .child(div().text_3xl().child("Deploying to your board"))
                            .child(
                                div()
                                    .text_color(theme.colors.muted_foreground)
                                    .text_center()
                                    .text_align(gpui_kit::TextAlign::Center)
                                    .child("Programming the firmware via ST-LINK"),
                            ),
                    ),
            )
            // Tasks
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_4()
                    .child(
                        Progress::new("deploy")
                            .w_full()
                            .value(self.progress)
                            .large()
                            .when(self.progress < 0., |bar| bar.loading(true)),
                    )
                    .child(
                        div()
                            .child(format!("{}%", self.progress))
                            .when(self.progress < 0., |label| label.hidden()),
                    ),
            )
            .child(
                div()
                    .v_flex()
                    .p_4()
                    .gap_4()
                    .bg(theme.colors.secondary)
                    .border_color(theme.colors.border)
                    .border_1()
                    .rounded_md()
                    .child(status_marker::stage_marker(
                        "Preparing Deployment",
                        self.status(DeployStep::Preparing),
                        cx,
                    ))
                    .child(status_marker::stage_marker(
                        "Programming firmware via ST-LINK",
                        self.status(DeployStep::Deploying),
                        cx,
                    ))
                    .child(status_marker::stage_marker(
                        "Saving project",
                        self.status(DeployStep::Saving),
                        cx,
                    )),
            )
    }
}
