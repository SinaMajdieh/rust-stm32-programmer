use backend::project::Project;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    WeakEntity, Window,
    base::StyledExt,
    component::{ActiveTheme, Colorize},
    div,
};

use crate::editor::{
    QuickActionMenu, QuickActionMenuEvent,
    compile::{Build, BuildEvent},
    deploy::{Deploy, DeployEvent},
    generation::{Generation, GenerationEvent},
    stage::{StageState, StageView},
};

/// Identifies the currently displayed editor stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorState {
    /// The code-generation stage.
    Generation,
    /// The project build stage.
    Build,
    /// The firmware deployment stage.
    Deploy,
}

/// Coordinates the project's generation, build, and deployment stages.
#[derive(Debug)]
pub struct Editor {
    project: Entity<Project>,
    quickactions: Entity<QuickActionMenu>,
    generation: Entity<Generation>,
    build: Entity<Build>,
    deploy: Entity<Deploy>,
    state: EditorState,
    _subscriptions: Vec<Subscription>,
}

impl Editor {
    /// Creates the editor, initializes its stages, and subscribes to their events.
    pub fn new(project: Project, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let project = cx.new(|_| project);
        let (quickactions, quickactions_sub) = init_quickactions(project.downgrade(), cx);
        let (generation, generation_sub) = init_genertation(project.downgrade(), window, cx);
        let (build, build_sub) = init_build(project.downgrade(), window, cx);
        let (deploy, deploy_sub) = init_deploy(project.downgrade(), window, cx);
        Self {
            project,
            quickactions,
            generation,
            build,
            deploy,
            state: EditorState::Generation,
            _subscriptions: vec![generation_sub, build_sub, deploy_sub, quickactions_sub],
        }
    }

    /// Switches the editor to the specified stage and refreshes its view.
    fn set_state(&mut self, state: EditorState, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    /// Switches to the build stage and starts building the project.
    fn build(&mut self, cx: &mut Context<Self>) {
        self.set_state(EditorState::Build, cx);
        self.build.update(cx, |build, cx| {
            build.build(cx);
        });
    }

    /// Switches to the deployment stage and starts deploying the project.
    fn deploy(&mut self, cx: &mut Context<Self>) {
        self.set_state(EditorState::Deploy, cx);
        self.deploy.update(cx, |deploy, cx| {
            deploy.deploy(cx);
        });
    }
}

// Methods for initializing views

/// Creates the quick-action menu and subscribes to its events.
fn init_quickactions(
    project: WeakEntity<Project>,
    cx: &mut Context<Editor>,
) -> (Entity<QuickActionMenu>, Subscription) {
    let quickactions = cx.new(|cx| QuickActionMenu::new(project, cx));
    let quickactions_sub = cx.subscribe(
        &quickactions,
        |this, _generation, event: &QuickActionMenuEvent, cx| match event {
            QuickActionMenuEvent::Prompt => {
                this.set_state(EditorState::Generation, cx);
                this.generation.update(cx, |generation, cx| {
                    generation.set_state(StageState::Ready, cx);
                });
            }
            QuickActionMenuEvent::Build => this.build(cx),
            QuickActionMenuEvent::Deploy => this.deploy(cx),
        },
    );

    (quickactions, quickactions_sub)
}

/// Creates the generation stage and subscribes to its events.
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
                this.quickactions.update(cx, |quickactions, cx| {
                    quickactions.set_generation_loading(state.is_busy(), cx);
                });
            }
        },
    );
    (generation, generation_subscription)
}

/// Creates the build stage and subscribes to its events.
fn init_build(
    project: WeakEntity<Project>,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> (Entity<Build>, Subscription) {
    let build = cx.new(|cx| Build::new(project, window, cx));
    let build_subscription =
        cx.subscribe(&build, |this, _build, event: &BuildEvent, cx| match event {
            BuildEvent::FixWithAI(error) => {
                this.set_state(EditorState::Generation, cx);
                this.generation.update(cx, |generation, cx| {
                    let Some(model) = generation
                        .prompt
                        .update(cx, |prompt, cx| prompt.selected_model(cx))
                    else {
                        return;
                    };
                    let Some(code) = this.project.read(cx).generated_code() else {
                        return;
                    };
                    generation.generate(
                        format!(
                            "fix the following error and give the final correct code. code: {code}, error: {error}"
                        ),
                        model,
                        cx,
                    );
                });
            }
            BuildEvent::ContinueToDeploy => this.deploy(cx),
            BuildEvent::StateChanged(state) => {
                this.quickactions.update(cx, |quickactions, cx| {
                    quickactions.set_build_loading(state.is_busy(), cx);
                })
            }
        });
    (build, build_subscription)
}

/// Creates the deployment stage and subscribes to its events.
fn init_deploy(
    project: WeakEntity<Project>,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> (Entity<Deploy>, Subscription) {
    let deploy = cx.new(|cx| Deploy::new(project, window, cx));
    let build_subscription =
        cx.subscribe(
            &deploy,
            |this, _deploy, event: &DeployEvent, cx| match event {
                DeployEvent::StateChanged(state) => {
                    this.quickactions.update(cx, |quickactions, cx| {
                        quickactions.set_deploy_loading(state.is_busy(), cx);
                    });
                }
            },
        );
    (deploy, build_subscription)
}

impl Render for Editor {
    /// Renders the quick-action sidebar and the currently selected editor stage.
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .h_flex()
            .items_start()
            .p_4()
            .gap_6()
            .child(
                div()
                    .bg(theme.colors.secondary.darken(0.4))
                    .h_full()
                    .min_w_64()
                    .max_w_128()
                    .flex_grow(1.)
                    .border_1()
                    .border_color(theme.colors.border)
                    .rounded_md()
                    .px_6()
                    .py_6()
                    .child(self.quickactions.clone()),
            )
            .child(div().h_full().flex_grow(5.).child(match self.state {
                EditorState::Generation => self.generation.clone().into_any_element(),
                EditorState::Build => self.build.clone().into_any_element(),
                EditorState::Deploy => self.deploy.clone().into_any_element(),
            }))
    }
}
