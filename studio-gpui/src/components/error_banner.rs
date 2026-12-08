use std::borrow::Cow;

use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window,
    base::{SelectableText, h_flex, v_flex},
    component::{
        ActiveTheme as _, WindowExt,
        button::{Button, ButtonVariants},
    },
    div, px,
};

/// Maximum number of characters displayed in the inline error banner.
///
/// The complete error message remains accessible through the "View more"
/// dialog.
const BANNER_MAX_CHARS: usize = 400;

/// Creates an error banner with a truncated message and a "View more" action.
///
/// Clicking "View more" opens a dialog containing the complete error message,
/// which can be selected and copied.
///
/// # Arguments
///
/// * `id` - Unique identifier for the banner's message container.
/// * `error` - Complete error message to display.
///
/// # Returns
///
/// An element representing the error banner.
pub fn error_banner(id: impl Into<ElementId>, error: impl Into<String>) -> impl IntoElement {
    ErrorBanner {
        id: id.into(),
        error: error.into(),
    }
}

#[derive(IntoElement)]
struct ErrorBanner {
    id: ElementId,
    error: String,
}

impl RenderOnce for ErrorBanner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let danger = cx.theme().danger;
        let preview = truncate_at_word(&self.error, BANNER_MAX_CHARS).into_owned();

        v_flex()
            .w_full()
            .min_w_0()
            .gap_1()
            .child(
                div()
                    .id(self.id)
                    .w_full()
                    .min_w_0() // Allows the container to shrink so its text can wrap.
                    .max_h_48()
                    .overflow_hidden()
                    .px_3()
                    .py_2()
                    .text_sm()
                    .text_color(danger)
                    .bg(danger.opacity(0.08))
                    .child(preview),
            )
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_end()
                    .child(view_more_button(self.error)),
            )
    }
}

/// Creates a button that opens the complete error message in a dialog.
///
/// The message is cloned when the click handler runs so it can be moved into
/// the dialog's content without consuming the handler's captured value.
fn view_more_button(error: String) -> impl IntoElement {
    Button::new("view-error-details")
        .ghost()
        .label("View more")
        .on_click(move |_, window, cx| {
            let error = error.clone();

            window.open_dialog(cx, move |dialog, _, cx| {
                dialog.width(px(800.)).title("Error details").child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap_3()
                        .child(
                            div()
                                .id("error-details-scroll")
                                .w_full()
                                .min_w_0()
                                .max_h_96()
                                .overflow_y_scroll()
                                .p_3()
                                .rounded_md()
                                .bg(cx.theme().muted)
                                .child(div().w_full().min_w_0().text_sm().child(
                                    SelectableText::new("error-details-text", error.clone()),
                                )),
                        )
                        .child(
                            h_flex().w_full().justify_end().child(
                                Button::new("close-error-details")
                                    .outline()
                                    .label("Close")
                                    .on_click(|_, window, cx| {
                                        window.close_dialog(cx);
                                    }),
                            ),
                        ),
                )
            });
        })
}

/// Truncates text to at most `max_chars` characters without splitting words.
///
/// Appends an ellipsis when truncation occurs. If the character limit falls
/// within a word, the word is excluded entirely. However, if the first word
/// itself exceeds the limit, it is truncated at the character boundary.
///
/// Counts Unicode scalar values rather than bytes, preventing UTF-8 code
/// points from being split. Returns a borrowed string when the input already
/// fits within the limit.
///
/// # Arguments
///
/// * `text` - Text to truncate.
/// * `max_chars` - Maximum number of characters to retain before the ellipsis.
///
/// # Returns
///
/// A borrowed string if no truncation is needed, or an owned truncated string
/// ending with an ellipsis.
fn truncate_at_word(text: &str, max_chars: usize) -> Cow<'_, str> {
    let Some((limit, _)) = text.char_indices().nth(max_chars) else {
        return Cow::Borrowed(text);
    };

    let head = &text[..limit];
    let kept = if text[limit..].starts_with(char::is_whitespace) {
        // The limit already falls on a word boundary.
        head
    } else {
        // Back up to the last whitespace so the final word stays whole.
        head.rsplit_once(char::is_whitespace)
            .map_or(head, |(before, _)| before)
    };

    Cow::Owned(format!("{}…", kept.trim_end()))
}
