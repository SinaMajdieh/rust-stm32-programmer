use backend::project::Project;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    WeakEntity, Window, base::StyledExt, div,
};

use crate::{
    components::workflow_stepper::{WorkflowStage, WorkflowStepper},
    editor::{
        compile::{Build, BuildEvent},
        generation::{Generation, GenerationEvent, GenerationState},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorState {
    Generation,
    Build,
    Deploy,
}

/// Coordinates the project's generation, build, and deployment stages.
#[derive(Debug)]
pub struct Editor {
    project: Entity<Project>,
    workflow_stepper: Entity<WorkflowStepper>,
    generation: Entity<Generation>,
    build: Entity<Build>,
    state: EditorState,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    /// Creates the editor and subscribes to stage events.
    pub fn new(project: Project, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let project = cx.new(|_| project);
        let workflow_stepper = init_stepper(cx);
        let (generation, generation_sub) = init_genertation(project.downgrade(), window, cx);
        let (build, build_sub) = init_build(project.downgrade(), window, cx);

        Self {
            project,
            workflow_stepper,
            generation,
            build,
            state: EditorState::Generation,
            _subscriptions: vec![generation_sub, build_sub],
        }
    }

    fn set_state(&mut self, state: EditorState, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    fn build(&mut self, cx: &mut Context<Self>) {
        self.set_state(EditorState::Build, cx);
        self.build.update(cx, |build, cx| {
            build.build(cx);
        });
    }

    fn deploy(&mut self, cx: &mut Context<Self>) {
        self.set_state(EditorState::Deploy, cx);
    }

    fn set_stepper_stage(&self, stage: WorkflowStage, cx: &mut Context<Self>) {
        self.workflow_stepper
            .update(cx, |stepper, cx| stepper.set_stage(stage, cx));
    }
    //
    //     /// Programs the board with the compiled firmware and reconciles stage states.
    //     fn handle_deploy(&mut self, deploy: Entity<Deploy>, cx: &mut Context<Self>) {
    //         let project = self.project.clone();
    //
    //         let input = match project.read(cx).prepare_program() {
    //             Ok(input) => input,
    //             Err(error) => {
    //                 deploy.update(cx, |stage, cx| {
    //                     stage.mark_failed(format!("Deployment preparation failed: {error}"), cx);
    //                 });
    //                 return;
    //             }
    //         };
    //
    //         cx.spawn(async move |this, cx| {
    //             let result = cx
    //                 .background_executor()
    //                 .spawn(async move { input.execute() })
    //                 .await;
    //
    //             let output = match result {
    //                 Ok(output) => output,
    //                 Err(error) => {
    //                     deploy.update(cx, |stage, cx| {
    //                         stage.mark_failed(format!("Deployment failed: {error}"), cx);
    //                     });
    //                     return;
    //                 }
    //             };
    //
    //             let result = project.update(cx, |project, cx| {
    //                 project.apply_program(output);
    //                 let save_result = project.save();
    //                 cx.notify();
    //                 save_result
    //             });
    //
    //             if result.is_ok() {
    //                 let _ = this.update(cx, |editor, cx| {
    //                     editor.sync_stage_states(cx);
    //                 });
    //             }
    //
    //             match result {
    //                 Ok(()) => {
    //                     deploy.update(cx, |stage, cx| stage.mark_success(cx));
    //                 }
    //                 Err(error) => {
    //                     deploy.update(cx, |stage, cx| {
    //                         stage.mark_failed(
    //                             format!("Deployment succeeded, but saving failed: {error}"),
    //                             cx,
    //                         );
    //                     });
    //                 }
    //             }
    //         })
    //         .detach();
    //     }
}

// Methods for initializing views

fn init_stepper(cx: &mut Context<Editor>) -> Entity<WorkflowStepper> {
    cx.new(|_| {
        WorkflowStepper::new("workflow-stepper")
            .stage(WorkflowStage::Generation)
            .generation_description("Ready for generating")
            .build_description("Ready to build")
            .deploy_description("Ready to deploy")
            .done_description("Yayy!")
    })
}

fn init_genertation(
    project: WeakEntity<Project>,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> (Entity<Generation>, Subscription) {
    let generation = cx.new(|cx| Generation::new(project, window, cx));
    let generation_subscription = cx.subscribe(
        &generation,
        |this, _generation, event: &GenerationEvent, cx| match event {
            GenerationEvent::ContinueToBuild => this.build(cx),
            GenerationEvent::StateChanged(state) => {
                if *state == GenerationState::Succeeded {
                    this.set_stepper_stage(WorkflowStage::Build, cx);
                }
            }
        },
    );
    (generation, generation_subscription)
}

fn init_build(
    project: WeakEntity<Project>,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> (Entity<Build>, Subscription) {
    let build = cx.new(|cx| Build::new(project, window, cx));
    let build_subscription =
        cx.subscribe(&build, |this, _build, event: &BuildEvent, cx| match event {
            BuildEvent::ContinueToDeploy => this.deploy(cx),
        });
    (build, build_subscription)
}

// fn init_deploy(
//     project: WeakEntity<Project>,
//     window: &mut Window,
//     cx: &mut Context<Editor>,
// ) -> (Entity<Deploy>, Subscription) {
//     let deploy = cx.new(|cx| Deploy::new(project, window, cx));
//     let build_subscription = cx.subscribe(&deploy, |_this, _deploy, _event: &DeployEvent, _cx| {});
//     (deploy, build_subscription)
// }

impl Render for Editor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .v_flex()
            .p_4()
            .gap_3()
            .child(self.workflow_stepper.clone())
            .child(match self.state {
                EditorState::Generation => self.generation.clone().into_any_element(),
                EditorState::Build => self.build.clone().into_any_element(),
                EditorState::Deploy => self.generation.clone().into_any_element(),
            })
    }
}
