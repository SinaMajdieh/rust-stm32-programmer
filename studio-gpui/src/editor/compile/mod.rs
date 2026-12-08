use std::time::Duration;

use backend::project::Project;
use gpui_kit::{
    AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, WeakEntity,
    Window, div,
};

use crate::{
    editor::{
        BuildFailed, BuildProgress, BuildSuccess,
        compile::{fail::BuildFailEvent, success::BuildSuccessEvent},
        stage::{StageState, StageView},
    },
    tokio_runtime::TokioRuntime,
};

pub mod fail;
pub mod progress;
pub mod success;

pub enum BuildEvent {
    ContinueToDeploy,
    StateChanged(StageState),
    FixWithAI(String),
}

/// UI component for the project's build stage.
///
/// The parent controller owns the build operation and updates the stage state
/// when compilation starts, succeeds, or fails.
pub struct Build {
    project: WeakEntity<Project>,
    state: StageState,
    progress: Entity<BuildProgress>,
    success: Entity<BuildSuccess>,
    fail: Entity<BuildFailed>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<BuildEvent> for Build {}

impl StageView for Build {
    fn state(&self) -> StageState {
        self.state
    }

    fn set_state(&mut self, state: StageState, cx: &mut Context<Self>) {
        self.state = state;
        cx.emit(BuildEvent::StateChanged(state));
        cx.notify();
    }

    fn set_error(&mut self, error: String, cx: &mut Context<Self>) {
        self.fail.update(cx, |fail, cx| {
            fail.set_error(error, cx);
        });
    }
}

impl Build {
    /// Creates a build stage in its initial state.
    pub fn new(project: WeakEntity<Project>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let progress = cx.new(|cx| BuildProgress::new(window, cx));
        let success = cx.new(|cx| BuildSuccess::new(window, cx));
        let success_sub = cx.subscribe(
            &success,
            |this, _success, event: &BuildSuccessEvent, cx| match event {
                BuildSuccessEvent::Continue => {
                    cx.emit(BuildEvent::ContinueToDeploy);
                }
                BuildSuccessEvent::ViewFiles => {
                    let Some(project) = this.project.upgrade() else {
                        eprint!("Project is no longer valid");
                        return;
                    };
                    let file = &project.read(cx).root;
                    if let Err(error) = open::that(file) {
                        eprint!("Failed to open files: {error}");
                    }
                }
            },
        );

        let fail = cx.new(|cx| BuildFailed::new(window, cx));
        let fail_sub = cx.subscribe(
            &fail,
            |this, _fail, event: &BuildFailEvent, cx| match event {
                BuildFailEvent::FixWithAi(error) => {
                    cx.emit(BuildEvent::FixWithAI(error.clone()));
                }
                BuildFailEvent::Rebuild => {
                    this.build(cx);
                }
                BuildFailEvent::EditCode => {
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

        let _subscriptions = vec![success_sub, fail_sub];
        Self {
            project,
            state: StageState::Progress,
            progress,
            success,
            fail,
            _subscriptions,
        }
    }

    fn report_progress(
        &mut self,
        message: &str,
        value: Option<f32>,
        duration: Option<Duration>,
        cx: &mut Context<Self>,
    ) {
        self.progress.update(cx, |progress, cx| {
            progress.log(message, cx);

            match value {
                Some(value) => match duration {
                    Some(duration) => progress.animate_to(value, duration, cx),
                    None => progress.set_progress(value, cx),
                },
                None => progress.set_indeterminate(cx),
            }
        });
    }

    /// Builds the generated code and reconciles stage states.
    pub(crate) fn build(&mut self, cx: &mut Context<Self>) {
        self.set_state(StageState::Progress, cx);

        let runtime = cx.global::<TokioRuntime>().handle().clone();

        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| {
                this.progress.update(cx, |progress, cx| {
                    progress.begin(cx);
                });
            });

            update_progress(
                &this,
                "Preparing build environment...",
                Some(10.),
                Some(Duration::from_millis(2500)),
                &runtime,
                cx,
            )
            .await;

            let project = match this.update(cx, |this, _| this.project.upgrade()) {
                Ok(Some(project)) => project,
                _ => {
                    report_failure(
                        &this,
                        "This project is no longer available".to_owned(),
                        "This project is no longer available".to_owned(),
                        cx,
                    );
                    return;
                }
            };

            let reload_result = project.update(cx, |project, _cx| project.reload_from_disk());

            if let Err(error) = reload_result {
                report_failure(
                    &this,
                    format!("Failed to reload project: {error}"),
                    error.to_string(),
                    cx,
                );
                return;
            }

            let input = match project.read_with(cx, |project, _cx| project.prepare_build()) {
                Ok(input) => input,
                Err(error) => {
                    report_failure(
                        &this,
                        format!("Build preparation failed: {error}"),
                        error.to_string(),
                        cx,
                    );
                    return;
                }
            };

            update_progress(
                &this,
                "Build environment ready. Compiling firmware...",
                Some(20.),
                Some(Duration::from_millis(1400)),
                &runtime,
                cx,
            )
            .await;

            let output = match cx
                .background_executor()
                .spawn(async move { input.compile() })
                .await
            {
                Ok(output) => output,
                Err(error) => {
                    report_failure(
                        &this,
                        format!("Compilation failed: {error}"),
                        error.to_string(),
                        cx,
                    );
                    return;
                }
            };

            update_progress(
                &this,
                "Compilation completed. Applying build output...",
                Some(80.),
                Some(Duration::from_millis(900)),
                &runtime,
                cx,
            )
            .await;

            let result = project.update(cx, |project, cx| {
                project.apply_build(output);

                let result = project.save();
                cx.notify();

                result
            });

            match result {
                Ok(()) => {
                    update_progress(
                        &this,
                        "Project saved successfully.",
                        Some(100.),
                        Some(Duration::from_millis(800)),
                        &runtime,
                        cx,
                    )
                    .await;

                    let _ = this.update(cx, |this, cx| {
                        this.set_state(StageState::Success, cx);
                    });
                }
                Err(error) => {
                    report_failure(
                        &this,
                        format!("Failed to save project: {error}"),
                        error.to_string(),
                        cx,
                    );
                }
            }
        })
        .detach();
    }
}

async fn wait(runtime: &tokio::runtime::Handle, duration: Duration) {
    let _ = runtime
        .spawn(async move {
            tokio::time::sleep(duration).await;
        })
        .await;
}

async fn update_progress(
    build: &WeakEntity<Build>,
    message: &str,
    value: Option<f32>,
    duration: Option<Duration>,
    runtime: &tokio::runtime::Handle,
    cx: &mut gpui_kit::AsyncApp,
) {
    let _ = build.update(cx, |build, cx| {
        build.report_progress(message, value, duration, cx);
    });

    if let Some(duration) = duration {
        wait(runtime, duration).await;
    }
}

fn report_failure(
    build: &WeakEntity<Build>,
    message: String,
    error: String,
    cx: &mut gpui_kit::AsyncApp,
) {
    let _ = build.update(cx, |build, cx| {
        build.report_progress(&message, None, None, cx);
        build.set_failed(error, cx);
    });
}

impl Render for Build {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        match self.state {
            StageState::Ready => div().into_any_element(),
            StageState::Progress => self.progress.clone().into_any_element(),
            StageState::Success => self.success.clone().into_any_element(),
            StageState::Failure => self.fail.clone().into_any_element(),
            _ => div().into_any_element(),
        }
    }
}
