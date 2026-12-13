use gpui::{App, AppContext, Bounds, QuitMode, TaskExt, WindowBounds, WindowOptions, px, size};

mod components;
mod platform {
    pub mod window;
}
mod views {
    pub mod home;
    pub mod settings;
}
mod app;
use gpui_platform::application;

use crate::app::{Page, PeeHole};

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: None,
                    is_movable: true,
                    window_min_size: Some(size(px(200.0), px(300.0))),
                    window_background: gpui::WindowBackgroundAppearance::Blurred,
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| PeeHole {
                        is_pinned_top: false,
                        current_page: Page::Home,
                        items: Vec::new(),
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
