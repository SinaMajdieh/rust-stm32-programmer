use backend::project::Project;
use gpui_kit::{
    App, Context, Entity, EventEmitter, IntoElement, ParentElement, Render, StyleRefinement,
    Styled, Subscription, WeakEntity, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::ActiveTheme,
    div,
};

use crate::editor::quickactions::quickaction_button::QuickActionButton;

pub enum QuickActionMenuEvent {
    Prompt,
    Build,
    Deploy,
}

#[derive(Default)]
struct ButtonState {
    enabled: bool,
    loading: bool,
}

#[derive(Default)]
struct ButtonStates {
    generation: ButtonState,
    build: ButtonState,
    deploy: ButtonState,
}

impl ButtonStates {
    fn is_busy(&self) -> bool {
        self.generation.loading || self.build.loading || self.deploy.loading
    }

    fn is_disabled(&self, button: &ButtonState) -> bool {
        !button.enabled || (self.is_busy() && !button.loading)
    }
}

pub struct QuickActionMenu {
    button_states: ButtonStates,
    _project_subscription: Option<Subscription>,
    style: StyleRefinement,
}

impl QuickActionMenu {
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

    fn sync_button_states(&mut self, project: &Entity<Project>, cx: &App) {
        let project = project.read(cx);

        self.button_states.generation.enabled = true;
        self.button_states.build.enabled = project.has_generation();
        self.button_states.deploy.enabled = project.has_valid_build();
    }

    pub fn set_generation_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.generation.loading = loading;
        cx.notify();
    }

    pub fn set_build_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.build.loading = loading;
        cx.notify();
    }

    pub fn set_deploy_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.button_states.deploy.loading = loading;
        cx.notify();
    }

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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let states = &self.button_states;

        v_flex()
            .w_full()
            .gap_4()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .child(div().text_xl().font_semibold().child("Quick Actions"))
                    .child(div().flex_1().h_0p5().bg(theme.colors.border)),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(
                        QuickActionButton::new("prompt", "Prompt", IconName::Sparkle)
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(QuickActionMenuEvent::Prompt);
                            }))
                            .disabled(states.is_disabled(&states.generation))
                            .loading(states.generation.loading),
                    )
                    .child(
                        QuickActionButton::new("build", "Build", IconName::Hammer)
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(QuickActionMenuEvent::Build);
                            }))
                            .disabled(states.is_disabled(&states.build))
                            .loading(states.build.loading),
                    )
                    .child(
                        QuickActionButton::new("deploy", "Deploy", IconName::Upload)
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(QuickActionMenuEvent::Deploy);
                            }))
                            .disabled(states.is_disabled(&states.deploy))
                            .loading(states.deploy.loading),
                    ),
            )
            .refine_style(&self.style)
    }
}
