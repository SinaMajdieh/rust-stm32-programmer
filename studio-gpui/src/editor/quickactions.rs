use backend::project::Project;
use gpui_kit::{
    App, Context, Entity, EventEmitter, IntoElement, ParentElement, Render, StyleRefinement,
    Styled, Subscription, WeakEntity, Window,
    assets::IconName,
    base::{Disableable, StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon},
    div,
};

use crate::components::action_button::ActionButton;

#[derive(Debug, Clone)]
/// Events emitted when a quick-action button is activated.
pub enum QuickActionMenuEvent {
    /// Requests navigation to the prompt stage.
    Prompt,
    /// Requests navigation to the build stage.
    Build,
    /// Requests navigation to the deployment stage.
    Deploy,
}

/// Tracks the enabled and loading states of a quick-action button.
#[derive(Default)]
struct ButtonState {
    enabled: bool,
    loading: bool,
}

/// Stores the states of all quick-action buttons.
#[derive(Default)]
struct ButtonStates {
    generation: ButtonState,
    build: ButtonState,
    deploy: ButtonState,
}

impl ButtonStates {
    /// Returns whether any quick-action operation is currently running.
    fn is_busy(&self) -> bool {
        self.generation.loading || self.build.loading || self.deploy.loading
    }

    /// Determines whether a button should be disabled.
    ///
    /// A button is disabled if it is unavailable or another operation is
    /// running. The button currently performing an operation remains enabled
    /// so its loading state can be displayed.
    fn is_disabled(&self, button: &ButtonState) -> bool {
        !button.enabled || (self.is_busy() && !button.loading)
    }
}

/// Builds a quick-action button with the shared styling, state handling,
/// and click behavior that emits `event`.
fn quick_action(
    id: &'static str,
    title: &'static str,
    icon: IconName,
    event: QuickActionMenuEvent,
    states: &ButtonStates,
    state: &ButtonState,
    cx: &mut Context<QuickActionMenu>,
) -> ActionButton {
    ActionButton::new(id)
        .title(title)
        .title_style(|s| s.text_base().font_semibold())
        .icon(Icon::new(icon))
        .icon_style(|s| s.size_5())
        .gap_2()
        .min_h_11()
        .px_2()
        .py_1()
        .rounded_lg()
        .on_click(cx.listener(move |_, _, _, cx| {
            cx.emit(event.clone());
        }))
        .disabled(states.is_disabled(state))
        .loading(state.loading)
}

/// Displays project actions and reflects their availability and loading states.
pub struct QuickActionMenu {
    button_states: ButtonStates,
    _project_subscription: Option<Subscription>,
    style: StyleRefinement,
}

impl QuickActionMenu {
    /// Creates the quick-action menu and observes changes to the project.
    pub fn new(project: WeakEntity<Project>, cx: &mut Context<Self>) -> Self {
        let mut menu = Self {
            button_states: ButtonStates::default(),
            _project_subscription: None,
            style: StyleRefinement::default(),
        };

        if let Some(project_entity) = project.upgrade() {
            menu.sync_button_states(&project_entity, cx);
        }

        menu._project_subscription = Self::observe_project(project, cx);

        menu
    }

    /// Synchronizes button availability with the current project state.
    fn sync_button_states(&mut self, project: &Entity<Project>, cx: &App) {
        let project = project.read(cx);

        self.button_states.generation.enabled = true;
        self.button_states.build.enabled = project.has_generation();
        self.button_states.deploy.enabled = project.has_valid_build();
    }

    /// Updates the generation button's loading state.
    pub fn set_generation_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.generation.loading = loading;
        cx.notify();
    }

    /// Updates the build button's loading state.
    pub fn set_build_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.build.loading = loading;
        cx.notify();
    }

    /// Updates the deployment button's loading state.
    pub fn set_deploy_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.deploy.loading = loading;
        cx.notify();
    }

    /// Observes project changes and refreshes the button availability accordingly.
    ///
    /// Returns `None` if the project entity is no longer available.
    fn observe_project(
        project: WeakEntity<Project>,
        cx: &mut Context<Self>,
    ) -> Option<Subscription> {
        let project = project.upgrade()?;

        Some(cx.observe(&project, |this, project, cx| {
            this.sync_button_states(&project, cx);
            cx.notify();
        }))
    }
}

impl Styled for QuickActionMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl EventEmitter<QuickActionMenuEvent> for QuickActionMenu {}

impl Render for QuickActionMenu {
    /// Renders the quick-action buttons with their current availability and loading states.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = cx.theme().colors.border;
        let states = &self.button_states;

        v_flex()
            .w_full()
            .gap_3()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .child(div().text_lg().font_semibold().child("Quick Actions"))
                    .child(div().flex_1().h_px().bg(border)),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(quick_action(
                        "prompt",
                        "Prompt",
                        IconName::Sparkle,
                        QuickActionMenuEvent::Prompt,
                        states,
                        &states.generation,
                        cx,
                    ))
                    .child(quick_action(
                        "build",
                        "Build",
                        IconName::Hammer,
                        QuickActionMenuEvent::Build,
                        states,
                        &states.build,
                        cx,
                    ))
                    .child(quick_action(
                        "deploy",
                        "Deploy",
                        IconName::Upload,
                        QuickActionMenuEvent::Deploy,
                        states,
                        &states.deploy,
                        cx,
                    )),
            )
            .refine_style(&self.style)
    }
}
