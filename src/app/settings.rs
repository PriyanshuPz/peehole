use gpui::{Context, Window};

use crate::{
    app::state::PeeHole,
    error::{AppResult, report_error},
    models::{
        appearance::{AccentColor, AnimationSpeed, AppTheme},
        settings::Hotkey,
    },
    state::settings::SettingToggle,
};

impl PeeHole {
    fn handle_settings_result(
        &mut self,
        operation: &'static str,
        title: &'static str,
        result: AppResult<()>,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = result {
            self.handle_error_with_title(operation, title, &error, cx);
        }

        cx.notify();
    }

    pub fn init_settings(&mut self, window: &Window, cx: &mut Context<Self>) {
        let result = self.settings.init_tray(window);

        self.handle_settings_result("tray.init", "Failed to initialize system tray", result, cx);

        if self.settings.tray_available {
            let result = self.settings.init_hotkey(window);

            self.handle_settings_result(
                "hotkey.init",
                "Failed to initialize global shortcut",
                result,
                cx,
            );
        }

        let result = self.settings.init_pin(window);

        self.handle_settings_result(
            "window.pin.init",
            "Failed to initialize window pin",
            result,
            cx,
        );
    }

    pub fn toggle_pin(&mut self, window: &Window, cx: &mut Context<Self>) {
        let result = self.settings.toggle_pin(window);

        self.handle_settings_result(
            "window.pin.toggle",
            "Failed to toggle window pin",
            result,
            cx,
        );
    }

    pub fn toggle_setting(&mut self, setting: SettingToggle, cx: &mut Context<Self>) {
        let result = self.settings.toggle(setting);

        self.handle_settings_result("settings.toggle", "Failed to save setting", result, cx);
    }

    pub fn change_hotkey(&mut self, hotkey: Hotkey, window: &Window, cx: &mut Context<Self>) {
        let result = self.settings.change_hotkey(hotkey, window);

        self.handle_settings_result("hotkey.change", "Failed to change shortcut", result, cx);
    }

    pub fn toggle_hotkey(&mut self, window: &Window, cx: &mut Context<Self>) {
        let result = self.settings.toggle_hotkey(window);

        self.handle_settings_result("hotkey.toggle", "Failed to update shortcut", result, cx);
    }

    pub fn set_theme(&mut self, theme: AppTheme, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.settings.set_theme(theme, window, cx);

        self.handle_settings_result("settings.theme", "Failed to save theme", result, cx);
    }

    pub fn set_accent(&mut self, accent: AccentColor, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.settings.set_accent(accent, window, cx);

        self.handle_settings_result("settings.accent", "Failed to save accent", result, cx);
    }

    pub fn toggle_animations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.settings.toggle_animations(window, cx);

        self.handle_settings_result(
            "settings.animations",
            "Failed to save animation setting",
            result,
            cx,
        );
    }

    pub fn set_animation_speed(
        &mut self,
        speed: AnimationSpeed,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let result = self.settings.set_animation_speed(speed, window, cx);

        self.handle_settings_result(
            "settings.animation_speed",
            "Failed to save animation speed",
            result,
            cx,
        );
    }
    pub fn toggle_easter_eggs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.settings.toggle_easter_eggs();

        if let Err(error) = result {
            self.handle_error_with_title(
                "settings.easter_eggs",
                "Failed to save settings",
                &error,
                cx,
            );
        }

        let enabled = !self.settings.settings.disable_easter_eggs;

        if let Err(error) = self.christmas.set_enabled(enabled, window) {
            report_error("christmas.set_enabled", &error);
        }

        cx.notify();
    }
}
