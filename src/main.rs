#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod components;

use gpui::{App, AppContext, Bounds, QuitMode, WindowBounds, WindowOptions, px, size};

mod animation;
mod app;
mod assets;
mod diagnostics;
mod error;
mod models;
mod platform;
mod state;
mod storage;
mod theme;
mod updater;
mod version;
mod views;

mod easter_eggs;

use crate::{
    app::state::PeeHole,
    error::{AppError, report_error, report_fatal_error, report_fatal_error_with_title},
    storage::{load_settings, load_workspace},
    theme::PeeholeTheme,
};

use assets::Assets;
use gpui_platform::application;

fn main() {
    diagnostics::init_panic_hook();

    let _logging_guard = match diagnostics::init_logging() {
        Ok(guard) => Some(guard),

        Err(error) => {
            #[cfg(debug_assertions)]
            eprintln!("Logging initialization failed: {error}");

            #[cfg(not(debug_assertions))]
            let _ = error;

            None
        }
    };

    tracing::info!("Initializing application");

    application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);

            tracing::debug!("GPUI components initialized");

            let settings = match load_settings() {
                Ok(settings) => settings,

                Err(error) => {
                    report_fatal_error_with_title(
                        "startup.settings.load",
                        "Failed to load settings",
                        &error,
                    );

                    cx.quit();
                    return;
                }
            };

            let workspace = match load_workspace() {
                Ok(workspace) => workspace,

                Err(error) => {
                    report_fatal_error_with_title(
                        "startup.workspace.load",
                        "Failed to load workspace",
                        &error,
                    );

                    cx.quit();
                    return;
                }
            };

            PeeholeTheme::apply(&settings.appearance, None, cx);

            tracing::debug!("Application theme initialized");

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
                move |_, cx| {
                    let app = PeeHole::new(cx, settings, workspace);

                    cx.new(|_| app)
                },
            );

            cx.spawn(async move |cx| {
                let handle = match window_handle.await {
                    Ok(handle) => handle,

                    Err(error) => {
                        tracing::error!(
                            error = %error,
                            "GPUI window creation failed"
                        );

                        report_fatal_error("startup.window.open", &AppError::WindowCreation);

                        let _ = cx.update(|cx| cx.quit());

                        return;
                    }
                };

                tracing::info!("Main window created");

                let result = handle.update(cx, |this, window, cx| {
                    let native_events_available = match this.init_native_events(window, cx) {
                        Ok(()) => true,

                        Err(error) => {
                            this.handle_error_with_title(
                                "native.events.init",
                                "Failed to initialize native events",
                                &error,
                                cx,
                            );

                            false
                        }
                    };

                    this.init_settings(window, cx);
                    this.init_search(window, cx);

                    if native_events_available {
                        this.init_drop_target(window, cx);
                    }

                    if native_events_available {
                        let enabled = !this.settings.settings.disable_easter_eggs;

                        if let Err(error) = this.christmas.set_enabled(enabled, window) {
                            report_error("christmas.init", &error);
                        }
                    }
                    if !diagnostics::is_logging_active() {
                        this.toast_warning("Application logging is unavailable", cx);
                    }

                    tracing::info!(
                        tray_available = this.settings.tray_available,
                        hotkey_registered = this.settings.hotkey_registered,
                        "Application initialization completed"
                    );

                    this.init_updates(cx);

                    cx.notify();
                });

                if let Err(error) = result {
                    tracing::error!(
                        error = %error,
                        "GPUI window initialization failed"
                    );

                    report_fatal_error("startup.window.init", &AppError::WindowInitialization);

                    let _ = cx.update(|cx| cx.quit());
                }
            })
            .detach();

            cx.activate(true);
        });

    tracing::info!("Application shutdown completed");
}
