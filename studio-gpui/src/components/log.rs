use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Refineable, Render, SharedString,
    StyleRefinement, Styled, Window,
    base::{h_flex, v_flex},
    component::{ActiveTheme, scroll::ScrollableElement},
    div,
};

/// A single entry in a [`Log`], containing a timestamp and a message.
#[derive(Clone, Debug)]
pub struct LogEntry {
    timestamp: SharedString,
    message: SharedString,
}

impl LogEntry {
    /// Creates a log entry with the given timestamp and message.
    ///
    /// Both values are converted into [`SharedString`] for efficient sharing.
    pub fn new(timestamp: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        Self {
            timestamp: timestamp.into(),
            message: message.into(),
        }
    }
}

/// A scrollable log view displaying timestamped messages.
///
/// Entries are rendered in insertion order, with timestamps and messages
/// displayed separately. The log supports incremental updates, bulk
/// replacement, and custom styling.
pub struct Log {
    entries: Vec<LogEntry>,
    style: StyleRefinement,
    scroll_id: SharedString,
}

#[allow(dead_code)]
impl Log {
    /// Creates an empty log with the default styling and scroll identifier.
    ///
    /// Use [`Log::scroll_id`] to provide a different identifier when multiple
    /// log views are displayed in the same window.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            style: StyleRefinement::default(),
            scroll_id: "build-log-scroll".into(),
        }
    }

    /// Appends a log entry with an explicit timestamp.
    ///
    /// Notifies GPUI that the log has changed so the view can be re-rendered.
    ///
    /// # Arguments
    ///
    /// * `timestamp` - Timestamp displayed alongside the message.
    /// * `message` - Log message to append.
    /// * `cx` - Entity context used to notify the application of the update.
    pub fn log(
        &mut self,
        timestamp: impl Into<SharedString>,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.entries.push(LogEntry::new(timestamp, message));
        cx.notify();
    }

    /// Appends a log entry without a timestamp.
    ///
    /// Equivalent to calling [`Log::log`] with an empty timestamp.
    pub fn log_message(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.log("", message, cx);
    }

    /// Appends multiple existing log entries.
    ///
    /// Notifies GPUI once after all entries have been added.
    ///
    /// # Arguments
    ///
    /// * `entries` - Iterator yielding the entries to append.
    /// * `cx` - Entity context used to notify the application of the update.
    pub fn log_many(
        &mut self,
        entries: impl IntoIterator<Item = LogEntry>,
        cx: &mut Context<Self>,
    ) {
        self.entries.extend(entries);
        cx.notify();
    }

    /// Removes all log entries.
    ///
    /// Notifies GPUI so the empty log is rendered.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.entries.clear();
        cx.notify();
    }

    /// Replaces all existing entries with the provided entries.
    ///
    /// Notifies GPUI after replacing the collection.
    ///
    /// # Arguments
    ///
    /// * `entries` - Iterator yielding the new set of log entries.
    /// * `cx` - Entity context used to notify the application of the update.
    pub fn set_entries(
        &mut self,
        entries: impl IntoIterator<Item = LogEntry>,
        cx: &mut Context<Self>,
    ) {
        self.entries = entries.into_iter().collect();
        cx.notify();
    }

    /// Returns the number of entries currently stored in the log.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the log contains no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Sets the identifier of the scrollable log container.
    ///
    /// Use a unique identifier when multiple log views need independent
    /// scroll state.
    pub fn scroll_id(mut self, id: impl Into<SharedString>) -> Self {
        self.scroll_id = id.into();
        self
    }
}

impl Default for Log {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Log {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for Log {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let mut container = div()
            .border_1()
            .border_color(theme.colors.border)
            .max_h_24()
            .bg(theme.colors.secondary)
            .rounded_lg();

        // Apply custom refinements after the default styles.
        container.style().refine(&self.style);

        container.child(
            v_flex()
                .id(self.scroll_id.clone())
                .overflow_y_scrollbar()
                .w_full()
                .gap_2()
                .p_4()
                .children(self.entries.iter().map(|entry| {
                    h_flex()
                        .w_full()
                        .gap_2()
                        .justify_start()
                        .items_center()
                        .child(
                            div()
                                .flex_none()
                                .text_color(theme.colors.muted_foreground)
                                .child(entry.timestamp.clone()),
                        )
                        .child(
                            div()
                                .text_color(theme.colors.muted_foreground)
                                .child(entry.message.clone()),
                        )
                })),
        )
    }
}
