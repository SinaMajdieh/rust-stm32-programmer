#![allow(dead_code)]

use gpui_kit::{
    App, Context, ElementId, IntoElement, ParentElement, Render, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
    assets::IconName,
    base::{StyledExt, v_flex},
    component::{
        ActiveTheme, Icon, Sizable,
        stepper::{Stepper, StepperItem},
    },
    div,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WorkflowStage {
    #[default]
    Generation,
    Build,
    Deploy,
    Done,
}

impl WorkflowStage {
    fn index(self) -> usize {
        match self {
            Self::Generation => 0,
            Self::Build => 1,
            Self::Deploy => 2,
            Self::Done => 3,
        }
    }

    fn is_completed(self, index: usize) -> bool {
        index < self.index()
    }
}

#[derive(Clone, Debug)]
pub struct WorkflowStep {
    label: SharedString,
    description: SharedString,
    icon: Option<IconName>,
}

impl WorkflowStep {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: SharedString::default(),
            icon: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(IntoElement, Clone, Debug)]
pub struct WorkflowStepper {
    id: ElementId,
    stage: WorkflowStage,
    steps: [WorkflowStep; 4],
    style: StyleRefinement,
}

impl WorkflowStepper {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            stage: WorkflowStage::Generation,
            steps: [
                WorkflowStep::new("Generate"),
                WorkflowStep::new("Build"),
                WorkflowStep::new("Deploy"),
                WorkflowStep::new("Done").icon(IconName::Sparkle),
            ],
            style: StyleRefinement::default(),
        }
    }

    // Initial configuration

    pub fn stage(mut self, stage: WorkflowStage) -> Self {
        self.stage = stage;
        self
    }

    pub fn steps(mut self, steps: [WorkflowStep; 4]) -> Self {
        self.steps = steps;
        self
    }

    pub fn generation_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[0].description = description.into();
        self
    }

    pub fn build_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[1].description = description.into();
        self
    }

    pub fn deploy_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[2].description = description.into();
        self
    }

    pub fn done_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[3].description = description.into();
        self
    }

    pub fn done_icon(mut self, icon: IconName) -> Self {
        self.steps[3].icon = Some(icon);
        self
    }

    // Runtime state

    pub fn current_stage(&self) -> WorkflowStage {
        self.stage
    }

    pub fn set_stage(&mut self, stage: WorkflowStage, cx: &mut Context<Self>) {
        if self.stage == stage {
            return;
        }

        self.stage = stage;
        cx.notify();
    }

    pub fn set_description(
        &mut self,
        stage: WorkflowStage,
        description: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.steps[stage.index()].description = description.into();
        cx.notify();
    }

    pub fn set_active_description(
        &mut self,
        description: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.steps[self.stage.index()].description = description.into();
        cx.notify();
    }

    pub fn set_steps(&mut self, steps: [WorkflowStep; 4], cx: &mut Context<Self>) {
        self.steps = steps;
        cx.notify();
    }
}

impl Styled for WorkflowStepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for WorkflowStepper {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        <Self as RenderOnce>::render(self.clone(), window, cx)
    }
}

impl RenderOnce for WorkflowStepper {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let stage = self.stage;

        let items = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let icon = if stage.is_completed(index) {
                    Some(IconName::Check)
                } else {
                    step.icon
                };

                let description = if index == stage.index() {
                    step.description.clone()
                } else {
                    SharedString::default()
                };

                let mut item = StepperItem::new();

                if let Some(icon) = icon {
                    item = item.icon(Icon::new(icon).large());
                }

                item.child(
                    v_flex().items_center().child(step.label.clone()).child(
                        div()
                            .text_color(theme.colors.muted_foreground)
                            .child(description),
                    ),
                )
            })
            .collect::<Vec<_>>();

        div().p_8().refine_style(&self.style).child(
            Stepper::new(self.id.clone())
                .large()
                .disabled(true)
                .selected_index(stage.index())
                .text_center(true)
                .items(items),
        )
    }
}
