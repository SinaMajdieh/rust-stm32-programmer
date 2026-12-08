use std::time::Duration;

use backend::project::Project;
use gpui_kit::{
    AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, WeakEntity,
    Window, div,
};

use crate::{
    editor::{
        DeployFail, DeployProgress, DeploySuccess,
        deploy::{fail::DeployFailEvent, progress::DeployStep},
        stage::{StageState, StageView},
    },
    tokio_runtime::TokioRuntime,
};
pub mod fail;
pub mod progress;
pub mod success;

/// Events emitted by the deploy stage.
pub enum DeployEvent {
    StateChanged(StageState),
}

/// UI component for the project's deployment stage.
///
/// The parent controller owns the deployment operation and updates the state
/// when deployment starts, succeeds, or fails.
pub struct Deploy {
    project: WeakEntity<Project>,
    state: StageState,
    progress: Entity<DeployProgress>,
    success: Entity<DeploySuccess>,
    fail: Entity<DeployFail>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<DeployEvent> for Deploy {}

impl StageView for Deploy {
    fn state(&self) -> StageState {
        self.state
    }

    fn set_state(&mut self, state: StageState, cx: &mut Context<Self>) {
        self.state = state;
        cx.emit(DeployEvent::StateChanged(state));
        cx.notify();
    }

    fn set_error(&mut self, error: String, cx: &mut Context<Self>) {
        self.fail.update(cx, |fail, cx| {
            fail.set_error(error, cx);
        });
    }
}

impl Deploy {
    /// Creates a deploy stage in its initial state.
    pub fn new(project: WeakEntity<Project>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let progress = cx.new(|cx| DeployProgress::new(window, cx));
        let success = cx.new(|cx| DeploySuccess::new(window, cx));
        let fail = cx.new(|cx| DeployFail::new(window, cx));
        let fail_sub = cx.subscribe(
            &fail,
            |this, _fail, event: &DeployFailEvent, cx| match event {
                DeployFailEvent::Retry => {
                    this.deploy(cx);
                }
            },
        );

        let _subscriptions = vec![fail_sub];

        Self {
            project,
            state: StageState::Stale,
            progress,
            success,
            fail,
            _subscriptions,
        }
    }

    fn set_progress_step(&mut self, step: DeployStep, cx: &mut Context<Self>) {
        self.progress.update(cx, |progress, cx| {
            progress.set_step(step, cx);
        });
    }

    pub(crate) fn deploy(&mut self, cx: &mut Context<Self>) {
        self.set_state(StageState::Progress, cx);
        let runtime = cx.global::<TokioRuntime>().handle().clone();

        cx.spawn(async move |this, cx| {
            update_progress_step(&this, DeployStep::Preparing, cx);
            wait(&runtime, Duration::from_millis(1300)).await;

            let project = match this.update(cx, |this, _| this.project.upgrade()) {
                Ok(Some(project)) => project,
                _ => {
                    report_failure(&this, "This project is no longer available".to_owned(), cx);
                    return;
                }
            };

            let reload_result = project.update(cx, |project, _cx| project.reload_from_disk());

            if let Err(error) = reload_result {
                report_failure(&this, error.to_string(), cx);
                return;
            }

            let input = match project.read_with(cx, |project, _| project.prepare_program()) {
                Ok(input) => input,
                Err(error) => {
                    report_failure(&this, format!("Deploy preparation failed: {error}"), cx);
                    return;
                }
            };

            update_progress_step(&this, DeployStep::Deploying, cx);
            wait(&runtime, Duration::from_millis(1900)).await;

            let result = cx
                .background_executor()
                .spawn(async move { input.execute() })
                .await;

            let output = match result {
                Ok(output) => output,
                Err(error) => {
                    report_failure(&this, format!("Deployment failed: {error}"), cx);
                    return;
                }
            };

            update_progress_step(&this, DeployStep::Saving, cx);
            wait(&runtime, Duration::from_millis(800)).await;

            let result = project.update(cx, |project, cx| {
                project.apply_program(output);

                let save_result = project.save();
                cx.notify();

                save_result
            });

            match result {
                Ok(()) => {
                    let _ = this.update(cx, |deploy, cx| {
                        deploy.set_state(StageState::Success, cx);
                    });
                }
                Err(error) => {
                    report_failure(
                        &this,
                        format!("Deployment succeeded, but saving failed: {error}"),
                        cx,
                    );
                }
            }
        })
        .detach();
    }
}

fn update_progress_step(
    deploy: &WeakEntity<Deploy>,
    step: DeployStep,
    cx: &mut gpui_kit::AsyncApp,
) {
    let _ = deploy.update(cx, |deploy, cx| {
        deploy.set_progress_step(step, cx);
    });
}

async fn wait(runtime: &tokio::runtime::Handle, duration: Duration) {
    let _ = runtime
        .spawn(async move {
            tokio::time::sleep(duration).await;
        })
        .await;
}

fn report_failure(deploy: &WeakEntity<Deploy>, error: String, cx: &mut gpui_kit::AsyncApp) {
    let _ = deploy.update(cx, |deploy, cx| {
        deploy.set_failed(error, cx);
    });
}

impl Render for Deploy {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        match self.state {
            StageState::Ready => div().into_any_element(),
            StageState::Progress => self.progress.clone().into_any_element(),
            StageState::Success => self.success.clone().into_any_element(),
            StageState::Failure => self.fail.clone().into_any_element(),
            _ => div().into_any_element(),
        }
    }
}
