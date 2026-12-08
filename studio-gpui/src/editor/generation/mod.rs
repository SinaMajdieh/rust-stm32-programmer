mod fail;
mod progress;
mod prompt;
mod success;

use std::time::Duration;

use backend::{
    GenerationError, LlmGenerator, ModelId,
    project::{GenerationRequest, Project},
};
pub use fail::GenerationFailed;
use gpui_kit::{
    AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, WeakEntity,
    Window, div,
};
pub use progress::GenerationProgress;
pub use prompt::Prompt;
pub use success::GenerationSuccess;

use crate::{
    editor::{
        generation::{
            fail::GenerationFailEvent, progress::GenerationStep, prompt::PromptEvent,
            success::GenerationSuccessEvent,
        },
        stage::{StageState, StageView},
    },
    settings::Settings,
    tokio_runtime::TokioRuntime,
};

/// Events emitted by the generation stage.
pub enum GenerationEvent {
    /// The generation stage changed its state.
    StateChanged(StageState),
    /// Generation completed successfully and the user can proceed to the build stage.
    ContinueToBuild,
}

impl EventEmitter<GenerationEvent> for Generation {}

/// Manages the code-generation workflow and its UI.
#[derive(Debug)]
pub struct Generation {
    /// The prompt interface used to configure and submit a generation request.
    pub prompt: Entity<Prompt>,
    /// The progress interface displayed while generation is running.
    pub progress: Entity<GenerationProgress>,
    /// The failure interface displayed when generation fails.
    pub fail: Entity<GenerationFailed>,
    /// The success interface displayed when generation completes.
    pub success: Entity<GenerationSuccess>,
    project: WeakEntity<Project>,
    state: StageState,
    _subscriptions: Vec<Subscription>,
}

impl StageView for Generation {
    fn state(&self) -> StageState {
        self.state
    }

    fn set_state(&mut self, state: StageState, cx: &mut Context<Self>) {
        self.state = state;
        cx.emit(GenerationEvent::StateChanged(state));
        cx.notify();
    }

    fn set_error(&mut self, error: String, cx: &mut Context<Self>) {
        self.fail.update(cx, |fail, cx| {
            fail.set_error(error, cx);
        });
    }
}

impl Generation {
    /// Creates the generation stage and subscribes to its child components' events.
    pub fn new(project: WeakEntity<Project>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let project_prompt = project.upgrade().and_then(|project| {
            project
                .read(cx)
                .generation()
                .map(|generation| generation.request().prompt.clone())
        });

        let prompt = cx.new(|cx| {
            let prompt = Prompt::new(window, cx);

            if let Some(project_prompt) = &project_prompt {
                prompt.set_prompt_text(project_prompt, window, cx);
            }

            prompt
        });
        let prompt_subscription = cx.subscribe(
            &prompt,
            |this, _prompt, event: &PromptEvent, cx| match event {
                PromptEvent::Submit { prompt, model } => {
                    this.generate(prompt.clone(), model.clone(), cx);
                }
            },
        );

        let success = cx.new(|cx| GenerationSuccess::new(window, cx));
        let success_subscription = cx.subscribe(
            &success,
            |this, _success, event: &GenerationSuccessEvent, cx| match event {
                GenerationSuccessEvent::Continue => {
                    cx.emit(GenerationEvent::ContinueToBuild);
                }
                GenerationSuccessEvent::ViewCode => {
                    let Some(project) = this.project.upgrade() else {
                        eprint!("Project is no longer valid");
                        return;
                    };
                    let file = project.read(cx).project_file();
                    if let Err(error) = open::that(file) {
                        eprint!("Failed to open generated file: {error}");
                    }
                }
            },
        );

        let fail = cx.new(|cx| GenerationFailed::new(window, cx));
        let fail_subscription = cx.subscribe(
            &fail,
            |this, _fail, event: &GenerationFailEvent, cx| match event {
                GenerationFailEvent::Regenerate => {
                    this.prompt.update(cx, |prompt, cx| {
                        prompt.generate(cx);
                    });
                }
                GenerationFailEvent::BackToPrompt => {
                    this.set_state(StageState::Ready, cx);
                }
            },
        );

        let progress = cx.new(|cx| GenerationProgress::new(window, cx));

        let _subscriptions = vec![prompt_subscription, success_subscription, fail_subscription];

        Self {
            prompt,
            progress,
            fail,
            success,
            project,
            _subscriptions,
            state: StageState::Ready,
        }
    }

    /// Updates the generation progress indicator to the specified step.
    fn set_progress_step(&mut self, step: GenerationStep, cx: &mut Context<Self>) {
        self.progress.update(cx, |progress, cx| {
            progress.set_step(step, cx);
        });
    }

    /// Starts generating code for the project using the selected model.
    ///
    /// Updates the stage state and progress indicator, then runs generation
    /// asynchronously. On completion, applies and saves the generated code
    /// to the project.
    pub(crate) fn generate(&mut self, prompt: String, model: ModelId, cx: &mut Context<Self>) {
        self.set_state(StageState::Progress, cx);
        self.set_progress_step(GenerationStep::Preparing, cx);

        let settings = cx.global::<Settings>();

        let system_prompt = match settings.config.llm.system_prompt() {
            Ok(prompt) => prompt,
            Err(error) => {
                self.set_failed(error.to_string(), cx);
                return;
            }
        };

        let request = GenerationRequest::new(model.as_str(), prompt, Some(system_prompt));
        let generator_config = settings.config.llm.generator.clone();
        let runtime = cx.global::<TokioRuntime>().handle().clone();
        let project = self.project.clone();

        cx.spawn(async move |this, cx| {
            // Prepare the generation UI.
            wait(&runtime, 1500).await; // Arbitrary wait time
            update_progress(&this, cx, GenerationStep::Generating);

            // Generate the code.
            let result = runtime
                .spawn(async move {
                    let generator = LlmGenerator::from_config(generator_config);
                    let output = Project::generate_output(&request, &generator).await?;

                    Ok::<_, GenerationError>((request, output))
                })
                .await;

            let (request, output) = match result {
                Ok(Ok(result)) => result,
                Ok(Err(error)) => {
                    fail(&this, cx, error.to_string());
                    return;
                }
                Err(error) => {
                    fail(&this, cx, error.to_string());
                    return;
                }
            };

            // Apply the generated code to the project.
            update_progress(&this, cx, GenerationStep::Applying);
            wait(&runtime, 3000).await;

            let Some(project) = project.upgrade() else {
                fail(&this, cx, "The project is no longer available.");
                return;
            };

            // Save the updated project.
            update_progress(&this, cx, GenerationStep::Saving);
            wait(&runtime, 1500).await;

            let result = project.update(cx, |project, cx| {
                project.apply_generation(request, output);

                let save_result = project.save();
                cx.notify();

                save_result
            });

            match result {
                Ok(()) => succeed(&this, cx),
                Err(error) => fail(&this, cx, error.to_string()),
            }
        })
        .detach();
    }
}

/// Waits for the specified duration using the Tokio runtime.
///
/// Spawns a task to perform the sleep and awaits its completion.
async fn wait(runtime: &tokio::runtime::Handle, millis: u64) {
    let _ = runtime
        .spawn(async move {
            tokio::time::sleep(Duration::from_millis(millis)).await;
        })
        .await;
}

/// Updates the generation progress step if the generation entity is still alive.
fn update_progress(
    generation: &WeakEntity<Generation>,
    cx: &mut gpui_kit::AsyncApp,
    step: GenerationStep,
) {
    let _ = generation.update(cx, |generation, cx| {
        generation.set_progress_step(step, cx);
    });
}

/// Marks generation as failed if the generation entity is still alive.
fn fail(
    generation: &WeakEntity<Generation>,
    cx: &mut gpui_kit::AsyncApp,
    error: impl Into<String>,
) {
    let error = error.into();

    let _ = generation.update(cx, |generation, cx| {
        generation.set_failed(error, cx);
    });
}

/// Marks generation as successful if the generation entity is still alive.
fn succeed(generation: &WeakEntity<Generation>, cx: &mut gpui_kit::AsyncApp) {
    let _ = generation.update(cx, |generation, cx| {
        generation.set_state(StageState::Success, cx);
    });
}

impl Render for Generation {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        match self.state {
            StageState::Ready => self.prompt.clone().into_any_element(),
            StageState::Progress => self.progress.clone().into_any_element(),
            StageState::Failure => self.fail.clone().into_any_element(),
            StageState::Success => self.success.clone().into_any_element(),
            _ => div().into_any_element(),
        }
    }
}
