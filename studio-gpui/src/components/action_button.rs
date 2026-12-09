#![allow(dead_code)]

use gpui_kit::{
    App, ClickEvent, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
    base::v_flex,
    component::{
        ActiveTheme as _, Disableable, Icon, Sizable, Size, StyledExt as _,
        button::{Button, ButtonVariant, ButtonVariants},
        spinner::Spinner,
    },
    div,
    prelude::FluentBuilder as _,
};

/// A full-width action button with an icon, title, and optional description.
///
/// Wraps [`Button`] while preserving its interaction and configuration APIs,
/// including click handling, variants, disabled state, loading state, tooltips,
/// and sizing.
///
/// The title, description, and icon can each be styled independently through
/// [`title_style`](Self::title_style), [`description_style`](Self::description_style),
/// and [`icon_style`](Self::icon_style).
#[derive(IntoElement)]
pub struct ActionButton {
    base: Button,
    icon: Option<Icon>,
    title: SharedString,
    description: Option<SharedString>,
    description_color: Option<Hsla>,
    loading: bool,
    style: StyleRefinement,
    title_style: StyleRefinement,
    description_style: StyleRefinement,
    icon_style: StyleRefinement,
}

impl ActionButton {
    /// Creates a new action button with the given element identifier.
    ///
    /// The button starts without an icon or description and is not loading.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            base: Button::new(id),
            icon: None,
            title: SharedString::default(),
            description: None,
            description_color: None,
            loading: false,
            style: StyleRefinement::default(),
            title_style: StyleRefinement::default(),
            description_style: StyleRefinement::default(),
            icon_style: StyleRefinement::default(),
        }
    }

    /// Sets the button's primary title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the optional description displayed below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the color of the description text.
    ///
    /// If omitted, the theme's muted foreground color is used.
    pub fn description_color(mut self, color: impl Into<Hsla>) -> Self {
        self.description_color = Some(color.into());
        self
    }

    /// Sets the icon displayed alongside the button text.
    ///
    /// The icon is replaced by a spinner while the button is loading.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Styles the title text using fluent style methods.
    ///
    /// Applied on top of the defaults (`text_lg` + `font_bold`), so anything
    /// you set here overrides them.
    ///
    /// ```ignore
    /// ActionButton::new("save").title("Save").title_style(|s| s.text_xl().font_semibold())
    /// ```
    pub fn title_style(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.title_style = f(self.title_style);
        self
    }

    /// Styles the description text using fluent style methods.
    ///
    /// ```ignore
    /// ActionButton::new("save").description("Saves the file").description_style(|s| s.text_sm())
    /// ```
    pub fn description_style(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.description_style = f(self.description_style);
        self
    }

    /// Styles the icon (and the loading spinner that replaces it) using
    /// fluent style methods.
    ///
    /// ```ignore
    /// ActionButton::new("save").icon(IconName::Save).icon_style(|s| s.size_8())
    /// ```
    pub fn icon_style(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.icon_style = f(self.icon_style);
        self
    }

    /// Registers a handler invoked when the button is clicked.
    ///
    /// The handler receives the click event, the current window, and the
    /// application context.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_click(handler);
        self
    }

    /// Sets the tooltip displayed when hovering over the button.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.base = self.base.tooltip(tooltip);
        self
    }

    /// Sets whether the button displays a loading indicator.
    ///
    /// When enabled, the configured icon is replaced with a spinner.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self.base = self.base.loading(loading);
        self
    }
}

impl Styled for ActionButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ButtonVariants for ActionButton {
    /// Applies a visual variant to the underlying button.
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.base = self.base.with_variant(variant);
        self
    }
}

impl Disableable for ActionButton {
    /// Sets whether the button is disabled.
    fn disabled(mut self, disabled: bool) -> Self {
        self.base = self.base.disabled(disabled);
        self
    }
}

impl Sizable for ActionButton {
    /// Sets the size of the underlying button.
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.base = self.base.with_size(size);
        self
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let description_color = self
            .description_color
            .unwrap_or_else(|| cx.theme().muted_foreground);

        let icon_style = self.icon_style;

        let text = v_flex()
            .w_full()
            .items_start()
            .justify_center()
            .gap_1()
            .child(
                div()
                    .text_lg()
                    .font_bold()
                    .child(self.title)
                    .refine_style(&self.title_style),
            )
            .when_some(self.description, |this, description| {
                this.child(
                    div()
                        .text_color(description_color)
                        .child(description)
                        .refine_style(&self.description_style),
                )
            });

        self.base
            .w_full()
            .min_h_16()
            .px_4()
            .py_1()
            .rounded_xl()
            .when(self.loading, |button| {
                // Spinner isn't `Styled`, so wrap it in a div that carries the icon style.
                button.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Spinner::new())
                        .refine_style(&icon_style),
                )
            })
            .when(!self.loading, |button| {
                button.when_some(self.icon, |button, icon| {
                    button.child(icon.refine_style(&icon_style))
                })
            })
            .child(text)
            .refine_style(&self.style)
    }
}
