use backend::project::Project;
use gpui_kit::{
    App, Context, Entity, Hsla, IntoElement, ParentElement, Render, StyleRefinement, Styled,
    Subscription, WeakEntity, Window,
    assets::IconName,
    base::{Disableable, StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, button::ButtonVariants},
    div,
};

use crate::components::action_button::ActionButton;

/// Tracks the availability and loading state of a resource action.
#[derive(Default)]
struct ResourceState {
    enabled: bool,
    loading: bool,
}

/// Stores the states of the available project resource actions.
#[derive(Default)]
struct ResourceStates {
    project: ResourceState,
    artifacts: ResourceState,
    code: ResourceState,
}

impl ResourceStates {
    /// Returns whether a resource action should be disabled.
    ///
    /// Unavailable actions and actions blocked by another running operation
    /// are disabled. The action currently running remains enabled.
    fn is_disabled(&self, resource: &ResourceState) -> bool {
        !resource.enabled
    }
}

/// Builds a compact, subtle resource button with the shared styling and
/// state handling. Clicking it calls `open` with the menu's project.
#[allow(clippy::too_many_arguments)]
fn resource_action(
    id: &'static str,
    title: &'static str,
    tooltip: &'static str,
    icon: IconName,
    muted: Hsla,
    open: fn(&WeakEntity<Project>, &mut App),
    states: &ResourceStates,
    state: &ResourceState,
    cx: &mut Context<ResourcesMenu>,
) -> ActionButton {
    ActionButton::new(id)
        .ghost()
        .title(title)
        .title_style(|s| s.text_sm().font_medium())
        .icon(Icon::new(icon))
        .icon_style(move |s| s.size_4().text_color(muted))
        .tooltip(tooltip)
        .gap_3()
        .min_h_8()
        .px_2()
        .py_1()
        .rounded_md()
        .on_click(cx.listener(move |this, _, _, cx| {
            open(&this.project, cx);
        }))
        .disabled(states.is_disabled(state))
        .loading(state.loading)
}

/// Displays shortcuts to the project's directories and generated resources.
pub struct ResourcesMenu {
    project: WeakEntity<Project>,
    resource_states: ResourceStates,
    _project_subscription: Option<Subscription>,
    style: StyleRefinement,
}

impl ResourcesMenu {
    /// Creates the resource menu and synchronizes it with the project state.
    pub fn new(project: WeakEntity<Project>, cx: &mut Context<Self>) -> Self {
        let mut menu = Self {
            project,
            resource_states: ResourceStates::default(),
            _project_subscription: None,
            style: StyleRefinement::default(),
        };

        if let Some(project_entity) = menu.project.upgrade() {
            menu.sync_resource_states(&project_entity, cx);
        }

        menu._project_subscription = Self::observe_project(&menu.project, cx);

        menu
    }

    /// Synchronizes resource availability with the current project state.
    fn sync_resource_states(&mut self, project: &Entity<Project>, cx: &App) {
        let project = project.read(cx);

        self.resource_states.project.enabled = true;
        self.resource_states.code.enabled = project.has_generation();
        self.resource_states.artifacts.enabled = project.has_valid_build();
    }

    pub fn open_directory(project: &WeakEntity<Project>, cx: &mut App) {
        let Some(project) = project.upgrade() else {
            eprint!("Project is no longer valid");
            return;
        };
        let dir = project.read(cx).root();
        if let Err(error) = open::that(dir) {
            eprint!("Failed to open generated file: {error}");
        }
    }

    pub fn open_code(project: &WeakEntity<Project>, cx: &mut App) {
        let Some(project) = project.upgrade() else {
            eprint!("Project is no longer valid");
            return;
        };
        let config = project.read(cx).config_file();
        if let Err(error) = open::that(config) {
            eprint!("Failed to open generated file: {error}");
        }
    }

    pub fn open_artifacts(project: &WeakEntity<Project>, cx: &mut App) {
        let Some(project) = project.upgrade() else {
            eprint!("Project is no longer valid");
            return;
        };
        if let Some(path) = project
            .read(cx)
            .build_result()
            .and_then(|build| build.artifacts().root())
        {
            if let Err(error) = open::that(path) {
                eprintln!("Failed to open generated file: {error}");
            }
        }
    }

    /// Observes project changes and refreshes resource availability.
    ///
    /// Returns `None` if the project entity is no longer available.
    fn observe_project(
        project: &WeakEntity<Project>,
        cx: &mut Context<Self>,
    ) -> Option<Subscription> {
        let project = project.upgrade()?;

        Some(cx.observe(&project, |this, project, cx| {
            this.sync_resource_states(&project, cx);
            cx.notify();
        }))
    }
}

impl Styled for ResourcesMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for ResourcesMenu {
    /// Renders shortcuts to the project's directories and generated resources.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let border = theme.colors.border;
        let muted = theme.muted_foreground;
        let states = &self.resource_states;

        v_flex()
            .w_full()
            .gap_2()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(muted)
                            .child("PROJECT RESOURCES"),
                    )
                    .child(div().flex_1().h_px().bg(border)),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap_0p5()
                    .child(resource_action(
                        "open-project-directory",
                        "Project Directory",
                        "Browse the project folder and its files.",
                        IconName::Folder,
                        muted,
                        ResourcesMenu::open_directory,
                        states,
                        &states.project,
                        cx,
                    ))
                    .child(resource_action(
                        "open-artifacts-directory",
                        "Build Artifacts",
                        "Browse compiled binaries and other build outputs.",
                        IconName::Package,
                        muted,
                        ResourcesMenu::open_artifacts,
                        states,
                        &states.artifacts,
                        cx,
                    ))
                    .child(resource_action(
                        "open-source-code",
                        "Generated Source",
                        "Browse the generated firmware source files.",
                        IconName::FileCode,
                        muted,
                        ResourcesMenu::open_code,
                        states,
                        &states.code,
                        cx,
                    )),
            )
            .refine_style(&self.style)
    }
}
