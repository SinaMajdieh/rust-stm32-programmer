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
    Window,
};
pub use progress::GenerationProgress;
pub use prompt::Prompt;
pub use success::GenerationSuccess;

use crate::{
    editor::generation::{
        fail::GenerationFailEvent, progress::GenerationStep, prompt::PromptEvent,
        success::GenerationSuccessEvent,
    },
    settings::Settings,
    tokio_runtime::TokioRuntime,
};

pub enum GenerationEvent {
    StateChanged(GenerationState),
    ContinueToBuild,
}

impl EventEmitter<GenerationEvent> for Generation {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationState {
    Prompt,
    Progress,
    Failed,
    Succeeded,
}

#[derive(Debug)]
pub struct Generation {
    pub prompt: Entity<Prompt>,
    pub progress: Entity<GenerationProgress>,
    pub fail: Entity<GenerationFailed>,
    pub success: Entity<GenerationSuccess>,
    project: WeakEntity<Project>,
    state: GenerationState,
    _subscriptions: Vec<Subscription>,
}

impl Generation {
    pub fn new(project: WeakEntity<Project>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| Prompt::new(window, cx));
        let prompt_subscription = cx.subscribe(
            &prompt,
            |this, _prompt, event: &PromptEvent, cx| match event {
                PromptEvent::Submit { prompt, model } => {
                    this.handle_generate(prompt.clone(), model.clone(), cx);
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
                    this.set_state(GenerationState::Prompt, cx);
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
            state: GenerationState::Prompt,
        }
    }

    fn set_state(&mut self, state: GenerationState, cx: &mut Context<Self>) {
        self.state = state;
        cx.emit(GenerationEvent::StateChanged(state));
        cx.notify();
    }

    fn set_failed(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.fail.update(cx, |fail, cx| {
            fail.set_error(error, cx);
        });

        self.set_state(GenerationState::Failed, cx);
    }

    fn set_progress_step(&mut self, step: GenerationStep, cx: &mut Context<Self>) {
        self.progress.update(cx, |progress, cx| {
            progress.set_step(step, cx);
        });
    }

    fn handle_generate(&mut self, prompt: String, model: ModelId, cx: &mut Context<Self>) {
        self.set_state(GenerationState::Progress, cx);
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
            Self::wait(&runtime, 1500).await; // Arbitrary wait time
            Self::update_progress(&this, cx, GenerationStep::Generating);

            // Generate the code.
            let result = runtime
                .spawn(async move {
                    let generator = LlmGenerator::from_config(generator_config)?;
                    let output = Project::generate_output(&request, &generator).await?;

                    Ok::<_, GenerationError>((request, output))
                })
                .await;

            let (request, output) = match result {
                Ok(Ok(result)) => result,
                Ok(Err(error)) => {
                    Self::fail(&this, cx, error.to_string());
                    return;
                }
                Err(error) => {
                    Self::fail(&this, cx, error.to_string());
                    return;
                }
            };

            // Apply the generated code to the project.
            Self::update_progress(&this, cx, GenerationStep::Applying);
            Self::wait(&runtime, 3000).await;

            let Some(project) = project.upgrade() else {
                Self::fail(&this, cx, "The project is no longer available.");
                return;
            };

            // Save the updated project.
            Self::update_progress(&this, cx, GenerationStep::Saving);
            Self::wait(&runtime, 1500).await;

            let result = project.update(cx, |project, cx| {
                project.apply_generation(request, output);

                let save_result = project.save();
                cx.notify();

                save_result
            });

            match result {
                Ok(()) => Self::succeed(&this, cx),
                Err(error) => Self::fail(&this, cx, error.to_string()),
            }
        })
        .detach();
    }

    async fn wait(runtime: &tokio::runtime::Handle, millis: u64) {
        let _ = runtime
            .spawn(async move {
                tokio::time::sleep(Duration::from_millis(millis)).await;
            })
            .await;
    }

    fn update_progress(
        generation: &WeakEntity<Self>,
        cx: &mut gpui_kit::AsyncApp,
        step: GenerationStep,
    ) {
        let _ = generation.update(cx, |generation, cx| {
            generation.set_progress_step(step, cx);
        });
    }

    fn fail(generation: &WeakEntity<Self>, cx: &mut gpui_kit::AsyncApp, error: impl Into<String>) {
        let error = error.into();

        let _ = generation.update(cx, |generation, cx| {
            generation.set_failed(error, cx);
        });
    }

    fn succeed(generation: &WeakEntity<Self>, cx: &mut gpui_kit::AsyncApp) {
        let _ = generation.update(cx, |generation, cx| {
            generation.set_state(GenerationState::Succeeded, cx);
        });
    }
}

impl Render for Generation {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        match self.state {
            GenerationState::Prompt => self.prompt.clone().into_any_element(),
            GenerationState::Progress => self.progress.clone().into_any_element(),
            GenerationState::Failed => self.fail.clone().into_any_element(),
            GenerationState::Succeeded => self.success.clone().into_any_element(),
        }
    }
}
