use std::collections::HashSet;

use gpui::{App, AppContext, Bounds, QuitMode, TaskExt, WindowBounds, WindowOptions, px, size};
mod assets;

use assets::Assets;
pub mod components;
mod storage;
mod platform {
    pub mod drag_n_drop;
    pub mod window;
}
mod views {
    pub mod home;
    pub mod settings;
}
mod models {
    pub mod item;
    pub mod item_kind;
    pub mod session;
    pub mod workspace;
}
mod app;
use gpui_platform::application;

use crate::{
    app::{Page, PeeHole},
    storage::load_workspace,
};

fn main() {
    application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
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
                    let app = PeeHole {
                        is_pinned_top: true,
                        current_page: Page::Home,
                        workspace: load_workspace().expect("Failed to load Peehole workspace"),
                        selected_items: HashSet::new(),
                        selection_anchor: None,
                        editing_item: None,
                        grid_focus: cx.focus_handle(),
                        rename_input: None,
                        rename_subscription: None,
                    };
                    cx.new(|_| app)
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
