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

/// Events emitted by the deployment stage.
pub enum DeployEvent {
    /// Indicates that the deployment stage has transitioned to a new state.
    StateChanged(StageState),
}

/// UI controller for the project's deployment stage.
///
/// Coordinates the deployment lifecycle, including project preparation,
/// firmware deployment, and saving the resulting project state.
///
/// The deployment operation runs asynchronously, with potentially
/// time-consuming execution delegated to GPUI's background executor.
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
    /// Creates a deployment stage associated with the given project.
    ///
    /// Initializes the progress, success, and failure views and subscribes
    /// to failure-view events. The initial stage state is
    /// [`StageState::Stale`].
    ///
    /// # Arguments
    ///
    /// * `project` - Weak reference to the project being deployed.
    /// * `window` - Window used to initialize the child views.
    /// * `cx` - Entity context used to create and subscribe to child entities.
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

    /// Updates the deployment progress view to display the specified step.
    ///
    /// # Arguments
    ///
    /// * `step` - Deployment operation currently being performed.
    /// * `cx` - Entity context used to update the progress view.
    fn set_progress_step(&mut self, step: DeployStep, cx: &mut Context<Self>) {
        self.progress.update(cx, |progress, cx| {
            progress.set_step(step, cx);
        });
    }

    /// Starts the deployment process asynchronously.
    ///
    /// The deployment process:
    ///
    /// 1. Prepares the project for deployment.
    /// 2. Reloads the project from disk.
    /// 3. Prepares the programming operation.
    /// 4. Executes the deployment in the background.
    /// 5. Applies the deployment output and saves the project.
    /// 6. Transitions to the success or failure state.
    ///
    /// Progress updates are reported throughout the process. The operation
    /// runs independently of the current UI interaction and is detached from
    /// the calling context.
    ///
    /// # Arguments
    ///
    /// * `cx` - Entity context used to access application services and spawn
    ///   the asynchronous deployment task.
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

            // Programming the target may block, so execute it outside the UI executor.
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

/// Updates the deployment progress view to display the specified step.
///
/// Uses the weak entity reference to avoid keeping the deployment stage alive
/// solely for a progress update.
///
/// # Arguments
///
/// * `deploy` - Weak reference to the deployment stage.
/// * `step` - Deployment operation currently being performed.
/// * `cx` - Asynchronous application context used to update the deployment entity.
fn update_progress_step(
    deploy: &WeakEntity<Deploy>,
    step: DeployStep,
    cx: &mut gpui_kit::AsyncApp,
) {
    let _ = deploy.update(cx, |deploy, cx| {
        deploy.set_progress_step(step, cx);
    });
}

/// Waits for the specified duration using the application's Tokio runtime.
///
/// Running the timer on the provided runtime avoids blocking the GPUI executor.
///
/// # Arguments
///
/// * `runtime` - Tokio runtime handle used to execute the timer.
/// * `duration` - Amount of time to wait.
async fn wait(runtime: &tokio::runtime::Handle, duration: Duration) {
    let _ = runtime
        .spawn(async move {
            tokio::time::sleep(duration).await;
        })
        .await;
}

/// Reports a deployment failure and transitions the stage to its failure state.
///
/// Forwards the error to the failure view and updates the deployment stage.
///
/// # Arguments
///
/// * `deploy` - Weak reference to the deployment stage.
/// * `error` - Error message displayed in the failure view.
/// * `cx` - Asynchronous application context used to update the deployment entity.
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
