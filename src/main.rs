#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod version;
use std::collections::HashSet;

use gpui::{App, AppContext, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};
mod assets;

use assets::Assets;
pub mod components;
mod platform;
mod storage;

mod views {
    pub mod home;
    pub mod settings;
}
mod app;
mod models;
use gpui_component::{Theme, ThemeMode};
use gpui_platform::application;

use crate::{
    app::{Page, PeeHole},
    models::search::SearchState,
    platform::{hotkey::register_hotkey, window::set_window_pin},
    storage::{load_settings, load_workspace},
};

fn main() {
    application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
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
                    let (settings, mut settings_error) = match load_settings() {
                        Ok(settings) => (settings, None),

                        Err(err) => (
                            Default::default(),
                            Some(format!("Failed to load settings: {err}")),
                        ),
                    };

                    let tray_available = crate::platform::tray::init_tray(window);

                    if !tray_available {
                        eprintln!("Failed to initialize system tray");
                    }

                    let hotkey_registered = tray_available
                        && settings.hotkey_enabled
                        && register_hotkey(window, settings.hotkey);

                    if settings.hotkey_enabled && !hotkey_registered {
                        settings_error = Some("Failed to register global shortcut.".into());
                    }

                    let is_pinned_top = if set_window_pin(window, settings.default_pin).is_some() {
                        settings.default_pin
                    } else {
                        crate::platform::window::is_window_pinned(window).unwrap_or(false)
                    };

                    let app = PeeHole {
                        settings,
                        settings_error,
                        hotkey_registered,
                        tray_available,
                        is_pinned_top,
                        current_page: Page::Home,
                        workspace: load_workspace().expect("Failed to load Peehole workspace"),
                        selected_items: HashSet::new(),
                        grid_focus: cx.focus_handle(),
                        selection_anchor: None,
                        editing_item: None,
                        rename_input: None,
                        rename_subscription: None,
                        drop_registration: None,
                        drop_task: None,
                        pending_drag: None,
                        renaming_item: None,
                        editing_text_item: None,
                        rename_error: None,
                        context_menu: None,
                        text_edit_input: None,
                        search: SearchState::default(),
                        search_input: None,
                        search_subscription: None,
                        items_scroll_handle: gpui::ScrollHandle::new(),
                    };

                    cx.new(|_| app)
                },
            );
            cx.spawn(async move |cx| match window_handle.await {
                Ok(handle) => {
                    if let Err(err) = handle.update(cx, |this, window, cx| {
                        this.init_drop_target(window, cx);
                        this.init_search(window, cx);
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
