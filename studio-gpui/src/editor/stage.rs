#![allow(dead_code)]
use gpui_kit::Context;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageState {
    Ready,
    Progress,
    Failure,
    Success,
    Stale,
}

impl StageState {
    pub fn is_ready(&self) -> bool {
        *self == StageState::Ready
    }

    pub fn is_busy(&self) -> bool {
        *self == StageState::Progress
    }

    pub fn is_failed(&self) -> bool {
        *self == StageState::Failure
    }

    pub fn is_succeeded(&self) -> bool {
        *self == StageState::Success
    }

    pub fn is_stale(&self) -> bool {
        *self == StageState::Stale
    }
}

pub trait StageView: Sized + 'static {
    fn state(&self) -> StageState;

    fn set_state(&mut self, state: StageState, cx: &mut Context<Self>);

    fn set_error(&mut self, error: String, cx: &mut Context<Self>);

    fn set_failed(&mut self, error: impl Into<String>, cx: &mut Context<Self>) {
        self.set_error(error.into(), cx);
        self.set_state(StageState::Failure, cx);
    }

    fn is_ready(&self) -> bool {
        self.state().is_ready()
    }

    fn is_busy(&self) -> bool {
        self.state().is_busy()
    }

    fn is_failed(&self) -> bool {
        self.state().is_failed()
    }

    fn is_succeeded(&self) -> bool {
        self.state().is_succeeded()
    }

    fn is_stale(&self) -> bool {
        self.state().is_stale()
    }
}
