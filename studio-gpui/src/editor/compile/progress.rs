use std::time::{Duration, Instant};

use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, Sizable, progress::Progress},
    div,
    prelude::FluentBuilder,
};

use crate::components::log::Log;

pub struct BuildProgress {
    progress: f32,
    started_at: Instant,
    log: Entity<Log>,
}

impl BuildProgress {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let log = cx.new(|_| Log::new().max_h_48());
        Self {
            progress: 0.,

            started_at: Instant::now(),
            log,
        }
    }

    pub fn begin(&mut self, cx: &mut Context<Self>) {
        self.progress = 0.;
        self.started_at = Instant::now();
        self.log.update(cx, |log, cx| {
            log.clear(cx);
        });
        self.log("Starting firmware build...", cx);
        cx.notify();
    }

    pub fn set_progress(&mut self, progress: f32, cx: &mut Context<Self>) {
        self.progress = progress.clamp(0., 100.);
        cx.notify();
    }

    pub fn set_indeterminate(&mut self, cx: &mut Context<Self>) {
        self.progress = -1.;
        cx.notify();
    }

    pub fn animate_to(&mut self, target: f32, duration: Duration, cx: &mut Context<Self>) {
        let start = self.progress.max(0.);
        let target = target.clamp(0., 100.);
        let started_at = Instant::now();

        cx.spawn(async move |this, cx| {
            loop {
                let elapsed = started_at.elapsed();
                let fraction = (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.);

                let value = start + (target - start) * fraction;

                this.update(cx, |this, cx| {
                    this.progress = value;
                    cx.notify();
                })
                .ok();

                if fraction >= 1. {
                    break;
                }

                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
    }

    pub fn log(&mut self, message: impl Into<gpui_kit::SharedString>, cx: &mut Context<Self>) {
        let elapsed = self.started_at.elapsed().as_secs();
        let timestamp = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);

        self.log.update(cx, |log, cx| {
            log.log(timestamp, message, cx);
        });
    }
}

impl Render for BuildProgress {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .v_flex()
            .justify_start()
            .border_1()
            .border_color(theme.colors.border)
            .rounded_md()
            .px_8()
            .py_12()
            .gap_8()
            // Header
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_start()
                    .gap_4()
                    .child(div().child(Icon::new(IconName::SquareTerminal).size_12()))
                    .child(
                        v_flex()
                            .items_start()
                            .justify_center()
                            .child(div().text_3xl().child("Building your Project"))
                            .child(
                                div()
                                    .text_color(theme.colors.muted_foreground)
                                    .text_center()
                                    .text_align(gpui_kit::TextAlign::Center)
                                    .child("Compiling the firmware for STM32"),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_4()
                    .child(
                        Progress::new("build")
                            .w_full()
                            .value(self.progress)
                            .large()
                            .when(self.progress < 0., |bar| bar.loading(true)),
                    )
                    .child(
                        div()
                            .child(format!("{:.0}%", self.progress))
                            .when(self.progress < 0., |label| label.hidden()),
                    ),
            )
            .child(self.log.clone())
    }
}
