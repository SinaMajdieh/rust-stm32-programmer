use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
    assets::IconName,
    base::{Disableable, StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Colorize, Icon, button::Button, spinner::Spinner},
    div,
    prelude::FluentBuilder,
};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct QuickActionButton {
    id: ElementId,
    title: SharedString,
    icon: IconName,
    style: StyleRefinement,
    on_click: Option<OnClick>,
    disabled: bool,
    loading: bool,
}

impl QuickActionButton {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon,
            style: StyleRefinement::default(),
            on_click: None,
            disabled: false,
            loading: false,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl Styled for QuickActionButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for QuickActionButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();

        Button::new(self.id)
            .disabled(self.disabled)
            .loading(self.loading)
            .when(self.loading, |button| button.icon(Spinner::new()))
            .w_full()
            .min_h_10()
            .px_4()
            .py_2()
            .rounded_lg()
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.secondary.darken(0.3))
            .when_some(self.on_click, |button, on_click| button.on_click(on_click))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_start()
                    .gap_4()
                    .when(!self.loading, |this| {
                        this.child(Icon::new(self.icon).size_4())
                    })
                    .child(
                        v_flex()
                            .w_full()
                            .items_start()
                            .justify_center()
                            .child(div().text_lg().font_bold().child(self.title)),
                    ),
            )
            .refine_style(&self.style)
    }
}
