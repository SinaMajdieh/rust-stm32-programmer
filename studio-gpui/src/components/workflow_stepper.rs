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

/// Represents the current stage of the project workflow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WorkflowStage {
    /// Code generation has not yet been completed.
    #[default]
    Generation,
    /// The generated code is being built.
    Build,
    /// The compiled firmware is being deployed.
    Deploy,
    /// All workflow stages have been completed.
    Done,
}

impl WorkflowStage {
    /// Returns the zero-based index corresponding to this stage.
    fn index(self) -> usize {
        match self {
            Self::Generation => 0,
            Self::Build => 1,
            Self::Deploy => 2,
            Self::Done => 3,
        }
    }

    /// Returns whether the step at the given index precedes the current stage.
    ///
    /// Steps preceding the current stage are considered completed.
    fn is_completed(self, index: usize) -> bool {
        index < self.index()
    }
}

/// Configuration for an individual step in a [`WorkflowStepper`].
///
/// Each step has a label, an optional description, and an optional icon.
#[derive(Clone, Debug)]
pub struct WorkflowStep {
    label: SharedString,
    description: SharedString,
    icon: Option<IconName>,
}

impl WorkflowStep {
    /// Creates a workflow step with the given label.
    ///
    /// The description and icon are empty by default.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            description: SharedString::default(),
            icon: None,
        }
    }

    /// Sets the description displayed beneath the step label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    /// Sets the icon displayed alongside the step label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// A stepper displaying the progress of a four-stage project workflow.
///
/// The stepper tracks generation, build, deployment, and completion. Completed
/// steps display a checkmark, while the current step displays its configured
/// description. Descriptions for inactive steps are hidden.
///
/// The workflow stage can be configured during initialization or updated at
/// runtime through the entity's state-management methods.
#[derive(IntoElement, Clone, Debug)]
pub struct WorkflowStepper {
    id: ElementId,
    stage: WorkflowStage,
    steps: [WorkflowStep; 4],
    style: StyleRefinement,
}

impl WorkflowStepper {
    /// Creates a workflow stepper with the default four stages.
    ///
    /// The initial stage is [`WorkflowStage::Generation`]. The final step uses
    /// a sparkle icon by default.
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

    /// Sets the initial workflow stage.
    ///
    /// This builder method configures the stage before the stepper is rendered.
    pub fn stage(mut self, stage: WorkflowStage) -> Self {
        self.stage = stage;
        self
    }

    /// Replaces all four workflow steps.
    ///
    /// The order must correspond to generation, build, deployment, and
    /// completion.
    pub fn steps(mut self, steps: [WorkflowStep; 4]) -> Self {
        self.steps = steps;
        self
    }

    /// Sets the description of the generation step.
    pub fn generation_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[0].description = description.into();
        self
    }

    /// Sets the description of the build step.
    pub fn build_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[1].description = description.into();
        self
    }

    /// Sets the description of the deployment step.
    pub fn deploy_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[2].description = description.into();
        self
    }

    /// Sets the description of the completion step.
    pub fn done_description(mut self, description: impl Into<SharedString>) -> Self {
        self.steps[3].description = description.into();
        self
    }

    /// Sets the icon displayed for the completion step.
    ///
    /// By default, the completion step uses [`IconName::Sparkle`].
    pub fn done_icon(mut self, icon: IconName) -> Self {
        self.steps[3].icon = Some(icon);
        self
    }

    // Runtime state

    /// Returns the currently active workflow stage.
    pub fn current_stage(&self) -> WorkflowStage {
        self.stage
    }

    /// Updates the current workflow stage.
    ///
    /// Notifies GPUI when the stage changes so the stepper is re-rendered.
    /// No notification is sent if the stage is already active.
    pub fn set_stage(&mut self, stage: WorkflowStage, cx: &mut Context<Self>) {
        if self.stage == stage {
            return;
        }

        self.stage = stage;
        cx.notify();
    }

    /// Updates the description of the specified workflow stage.
    ///
    /// Notifies GPUI after updating the description.
    pub fn set_description(
        &mut self,
        stage: WorkflowStage,
        description: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.steps[stage.index()].description = description.into();
        cx.notify();
    }

    /// Updates the description of the currently active stage.
    ///
    /// Notifies GPUI so the updated description is rendered.
    pub fn set_active_description(
        &mut self,
        description: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.steps[self.stage.index()].description = description.into();
        cx.notify();
    }

    /// Replaces all four workflow steps.
    ///
    /// Notifies GPUI after updating the step configuration.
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

                // Only the active step displays its description.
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
