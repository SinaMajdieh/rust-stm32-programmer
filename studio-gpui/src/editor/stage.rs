#![allow(dead_code)]

use gpui_kit::Context;

/// Represents the current state of an editor workflow stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageState {
    /// The stage is ready to start or be repeated.
    Ready,
    /// The stage is currently running.
    Progress,
    /// The stage failed to complete.
    Failure,
    /// The stage completed successfully.
    Success,
    /// The stage's result is outdated and may need to be regenerated.
    Stale,
}

impl StageState {
    /// Returns whether the stage is ready.
    pub fn is_ready(&self) -> bool {
        *self == StageState::Ready
    }

    /// Returns whether the stage is currently running.
    pub fn is_busy(&self) -> bool {
        *self == StageState::Progress
    }

    /// Returns whether the stage has failed.
    pub fn is_failed(&self) -> bool {
        *self == StageState::Failure
    }

    /// Returns whether the stage completed successfully.
    pub fn is_succeeded(&self) -> bool {
        *self == StageState::Success
    }

    /// Returns whether the stage's result is outdated.
    pub fn is_stale(&self) -> bool {
        *self == StageState::Stale
    }
}

/// Defines the state-management interface for an editor workflow stage.
pub trait StageView: Sized + 'static {
    /// Returns the current state of the stage.
    fn state(&self) -> StageState;

    /// Updates the stage state and performs any associated UI updates.
    fn set_state(&mut self, state: StageState, cx: &mut Context<Self>);

    /// Updates the error information displayed by the stage.
    fn set_error(&mut self, error: String, cx: &mut Context<Self>);

    /// Sets the stage's error and transitions it to the failure state.
    fn set_failed(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.set_error(error.into(), cx);
        self.set_state(StageState::Failure, cx);
    }

    /// Returns whether the stage is ready.
    fn is_ready(&self) -> bool {
        self.state().is_ready()
    }

    /// Returns whether the stage is currently running.
    fn is_busy(&self) -> bool {
        self.state().is_busy()
    }

    /// Returns whether the stage has failed.
    fn is_failed(&self) -> bool {
        self.state().is_failed()
    }

    /// Returns whether the stage completed successfully.
    fn is_succeeded(&self) -> bool {
        self.state().is_succeeded()
    }

    /// Returns whether the stage's result is outdated.
    fn is_stale(&self) -> bool {
        self.state().is_stale()
    }
}
