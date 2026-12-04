mod alert;
mod components;
mod demo;
mod editor;
mod projects;
mod settings;
mod studio;
mod tokio_runtime;
mod workspace;
use std::path::PathBuf;

use gpui_kit::assets::AllAssets;
use gpui_kit::{
    component::{Root, Theme, ThemeRegistry},
    *,
};
use gpui_navigation::{Navigator, NavigatorConfig};
use tracing_subscriber::EnvFilter;

use crate::settings::Settings;
use crate::studio::Studio;
use crate::tokio_runtime::TokioRuntime;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    gpui_kit::application()
        .with_assets(AllAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            init_theme(cx);

            cx.set_global(TokioRuntime::new());

            let bounds = Bounds::centered(None, size(px(1000.0), px(700.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("STM32 Studio".into()),
                        appears_transparent: false,
                        ..Default::default()
                    }),
                    window_min_size: Some(size(px(1000.0), px(700.0))),
                    ..Default::default()
                },
                |window, cx| {
                    Navigator::try_install(cx, NavigatorConfig::default())
                        .expect("failed to install navigator");
                    Settings::load("config.toml", cx).expect("Could not load config");

                    let studio = cx.new(|cx| Studio::new(window, cx));
                    cx.new(|cx| Root::new(studio, window, cx))
                },
            )
            .expect("failed to open STM32 Studio");

            cx.activate(true);
        });
}

pub fn init_theme(cx: &mut App) {
    let theme_name = SharedString::from("STM32 Studio Dark");

    let themes_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes");

    ThemeRegistry::watch_dir(themes_path, cx, move |cx| {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(&theme_name).cloned() {
            Theme::global_mut(cx).apply_config(&theme);
        }
    })
    .expect("failed to load GPUI themes");
}
