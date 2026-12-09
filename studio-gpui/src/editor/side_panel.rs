use backend::project::Project;
use gpui_kit::{
    AppContext, Context, Entity, EventEmitter, ParentElement, Render, Styled, Subscription,
    WeakEntity, Window,
    base::v_flex,
    component::{ActiveTheme, Colorize},
};

use crate::editor::{QuickActionMenu, QuickActionMenuEvent, ResourcesMenu};

impl EventEmitter<QuickActionMenuEvent> for SidePanel {}

pub struct SidePanel {
    pub quickactions: Entity<QuickActionMenu>,
    pub resources: Entity<ResourcesMenu>,
    _subscriptions: Vec<Subscription>,
}

impl SidePanel {
    pub fn new(project: WeakEntity<Project>, cx: &mut Context<Self>) -> Self {
        let (quickactions, quickactions_sub) = init_quickactions(project.clone(), cx);
        let resources = init_resources(project, cx);
        Self {
            quickactions,
            resources,
            _subscriptions: vec![quickactions_sub],
        }
    }

    pub fn quick_actions(&self) -> WeakEntity<QuickActionMenu> {
        self.quickactions.downgrade()
    }
}

// Methods for initializing views

/// Creates the quick-action menu and subscribes to its events.
fn init_quickactions(
    project: WeakEntity<Project>,
    cx: &mut Context<SidePanel>,
) -> (Entity<QuickActionMenu>, Subscription) {
    let quickactions = cx.new(|cx| QuickActionMenu::new(project, cx));
    let quickactions_sub = cx.subscribe(&quickactions, |_, _, event: &QuickActionMenuEvent, cx| {
        cx.emit((*event).clone())
    });

    (quickactions, quickactions_sub)
}

/// Creates the resources menu and forwards its events to the side panel.
fn init_resources(
    project: WeakEntity<Project>,
    cx: &mut Context<SidePanel>,
) -> Entity<ResourcesMenu> {
    cx.new(|cx| ResourcesMenu::new(project, cx))
}

impl Render for SidePanel {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.theme();
        v_flex()
            .bg(theme.colors.secondary.darken(0.4))
            .h_full()
            .min_w_72()
            .max_w_128()
            .flex_grow(1.)
            .border_1()
            .border_color(theme.colors.border)
            .rounded_md()
            .gap_3()
            .px_6()
            .py_6()
            .child(self.quickactions.clone())
            .child(self.resources.clone())
    }
}
