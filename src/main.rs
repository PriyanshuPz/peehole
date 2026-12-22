#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod components;

use gpui::{App, AppContext, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};

mod animation;
mod app;
mod assets;
mod models;
mod platform;
mod state;
mod storage;
mod theme;
mod updater;
mod version;

mod views;

use crate::{app::state::PeeHole, storage::load_settings, theme::PeeholeTheme};
use assets::Assets;
use gpui_platform::application;

fn main() {
    application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);

            let settings = load_settings().unwrap_or_default();

            PeeholeTheme::apply(&settings.appearance, None, cx);

            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            let window_handle = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: None,
                    is_movable: true,
                    window_min_size: Some(size(px(280.0), px(320.0))),
                    window_background: gpui::WindowBackgroundAppearance::Blurred,
                    ..Default::default()
                },
                |window, cx| {
                    let app = PeeHole::new(window, cx);
                    cx.new(|_| app)
                },
            );
            cx.spawn(async move |cx| match window_handle.await {
                Ok(handle) => {
                    if let Err(err) = handle.update(cx, |this, window, cx| {
                        this.settings.init_pin(window);

                        this.init_search(window, cx);
                        this.init_native_events(window, cx);
                        // this.init_updates(cx);
                        this.mock_update(cx);

                        this.settings.tray_available = crate::platform::tray::init_tray(window);

                        this.init_drop_target(window);

                        cx.notify();
                    }) {
                        eprintln!("Failed to initialize window: {err}");
                    }
                }

                Err(err) => {
                    eprintln!("Failed to open window: {err}");
                }
            })
            .detach();

            cx.activate(true);
        });
}
