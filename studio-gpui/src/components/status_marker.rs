use gpui_kit::{
    App, IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{
        ActiveTheme, Icon, Sizable,
        marker::{Marker, MarkerContent, MarkerIcon},
        spinner::Spinner,
    },
};

/// Represents the execution status of a workflow stage.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum StageStatus {
    /// The stage has not started yet.
    Waiting,
    /// The stage is currently being executed.
    Running,
    /// The stage completed successfully.
    Succeeded,
    /// The stage encountered an error.
    Failed,
}

/// Creates a status marker for a workflow stage.
///
/// Displays an icon and label whose appearance depends on the stage status.
/// Uses the application's active theme for status-specific colors.
///
/// # Arguments
///
/// * `label` - Text displayed alongside the status icon.
/// * `status` - Current execution status of the stage.
/// * `cx` - Application context used to access the active theme.
///
/// # Returns
///
/// An element representing the stage's status marker.
pub fn stage_marker(label: &'static str, status: StageStatus, cx: &App) -> impl IntoElement {
    let theme = cx.theme();

    match status {
        StageStatus::Waiting => Marker::new()
            .text_xl()
            .icon(
                MarkerIcon::new()
                    .child(Icon::new(IconName::Circle).large())
                    .text_color(theme.colors.muted_foreground),
            )
            .content(
                MarkerContent::new()
                    .text_color(theme.colors.foreground)
                    .ml_2()
                    .text(label),
            ),

        StageStatus::Running => Marker::new()
            .text_xl()
            .icon(
                MarkerIcon::new().child(
                    Spinner::new()
                        .icon(IconName::LoaderCircle)
                        .color(theme.colors.info)
                        .large(),
                ),
            )
            .content(
                MarkerContent::new()
                    .text_color(theme.colors.foreground)
                    .ml_2()
                    .text(label),
            ),

        StageStatus::Succeeded => Marker::new()
            .text_xl()
            .icon(
                MarkerIcon::new()
                    .child(Icon::new(IconName::CircleCheck).large())
                    .text_color(theme.colors.success),
            )
            .content(
                MarkerContent::new()
                    .text_color(theme.colors.foreground)
                    .ml_2()
                    .text(label),
            ),

        StageStatus::Failed => Marker::new()
            .text_xl()
            .icon(
                MarkerIcon::new()
                    .child(Icon::new(IconName::CircleX).large())
                    .text_color(theme.colors.danger),
            )
            .content(
                MarkerContent::new()
                    .text_color(theme.colors.foreground)
                    .ml_2()
                    .text(label),
            ),
    }
}
