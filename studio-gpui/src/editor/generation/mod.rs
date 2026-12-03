mod fail;
mod progress;
mod prompt;
mod success;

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
    editor::generation::prompt::PromptEvent, settings::Settings, tokio_runtime::TokioRuntime,
};

pub enum GenerationEvent {
    PromptSubmited,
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
                    cx.emit(GenerationEvent::PromptSubmited);
                    this.handle_generate(prompt.clone(), model.clone(), cx);
                }
            },
        );
        let _subscriptions = vec![prompt_subscription];
        Self {
            prompt,
            progress: cx.new(|cx| GenerationProgress::new(window, cx)),
            fail: cx.new(|cx| GenerationFailed::new(window, cx)),
            success: cx.new(|cx| GenerationSuccess::new(window, cx)),
            project,
            _subscriptions,
            state: GenerationState::Prompt,
        }
    }

    fn set_state(&mut self, state: GenerationState, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    fn set_failed(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.fail.update(cx, |fail, cx| {
            fail.set_error(error, cx);
        });

        self.set_state(GenerationState::Failed, cx);
    }

    fn handle_generate(&mut self, prompt: String, model: ModelId, cx: &mut Context<Self>) {
        self.set_state(GenerationState::Progress, cx);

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
        let tokio = cx.global::<TokioRuntime>().handle().clone();

        let project = self.project.clone();

        cx.spawn(async move |this, cx| {
            let result = tokio
                .spawn(async move {
                    let generator = LlmGenerator::from_config(generator_config)?;
                    let output = Project::generate_output(&request, &generator).await?;

                    Ok::<_, GenerationError>((request, output))
                })
                .await;

            let (request, output) = match result {
                Ok(Ok(result)) => result,
                Ok(Err(error)) => {
                    let _ = this.update(cx, |generation, cx| {
                        generation.set_failed(error.to_string(), cx);
                    });
                    return;
                }
                Err(error) => {
                    let _ = this.update(cx, |generation, cx| {
                        generation.set_failed(error.to_string(), cx);
                    });
                    return;
                }
            };

            let Some(project) = project.upgrade() else {
                let _ = this.update(cx, |generation, cx| {
                    generation.set_state(GenerationState::Failed, cx);
                });
                return;
            };

            let result = project.update(cx, |project, cx| {
                project.apply_generation(request, output);

                let save_result = project.save();

                cx.notify();

                save_result
            });

            match result {
                Ok(()) => {
                    let _ = this.update(cx, |generation, cx| {
                        generation.set_state(GenerationState::Succeeded, cx);
                    });
                }
                Err(error) => {
                    let _ = this.update(cx, |generation, cx| {
                        generation.set_failed(error.to_string(), cx);
                    });
                }
            }
        })
        .detach();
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
