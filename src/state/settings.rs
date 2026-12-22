use gpui::{App, Window};

use crate::{
    models::{
        appearance::{AccentColor, AnimationSpeed, AppTheme},
        settings::{Hotkey, Settings, UpdateSettings},
    },
    platform::{
        hotkey::{register_hotkey, unregister_hotkey},
        tray::init_tray,
        window::{is_window_pinned, set_window_pin, toggle_window_pin},
    },
    storage::{load_settings, save_settings},
    theme::PeeholeTheme,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingToggle {
    DefaultPin,
    CloseToQuit,
    SpawnNearCursor,
    SpawnCompact,
}

pub struct SettingsState {
    pub is_pinned_top: bool,
    pub tray_available: bool,
    pub settings: Settings,
    pub hotkey_registered: bool,
    pub updates: UpdateSettings,
    pub settings_error: Option<String>,
}

impl SettingsState {
    pub fn new(window: &Window) -> Self {
        let (settings, mut settings_error) = match load_settings() {
            Ok(settings) => (settings, None),

            Err(err) => (
                Settings::default(),
                Some(format!("Failed to load settings: {err}")),
            ),
        };

        let tray_available = init_tray(window);

        if !tray_available {
            eprintln!("Failed to initialize system tray");
        }

        let hotkey_registered =
            tray_available && settings.hotkey_enabled && register_hotkey(window, settings.hotkey);

        if settings.hotkey_enabled && !hotkey_registered {
            settings_error = Some("Failed to register global shortcut.".into());
        }

        let is_pinned_top = is_window_pinned(window).unwrap_or(false);

        Self {
            is_pinned_top,
            tray_available,
            settings,
            hotkey_registered,
            settings_error,
            updates: UpdateSettings::default(),
        }
    }

    pub fn init_pin(&mut self, window: &Window) {
        if set_window_pin(window, self.settings.default_pin).is_none() {
            self.settings_error = Some("Failed to initialize window pin.".into());
        }

        self.sync_pin(window);
    }

    pub fn sync_pin(&mut self, window: &Window) {
        if let Some(pinned) = is_window_pinned(window) {
            self.is_pinned_top = pinned;
        }
    }

    pub fn toggle_pin(&mut self, window: &Window) {
        self.settings_error = None;

        match toggle_window_pin(window) {
            Some(pinned) => {
                self.is_pinned_top = pinned;
            }

            None => {
                self.sync_pin(window);

                self.settings_error = Some("Failed to toggle window pin.".into());
            }
        }
    }

    pub fn persist(&mut self) {
        if let Err(err) = save_settings(&self.settings) {
            self.settings_error = Some(format!("Failed to save settings: {err}"));
        }
    }

    pub fn toggle(&mut self, setting: SettingToggle) {
        self.settings_error = None;

        let value = match setting {
            SettingToggle::DefaultPin => &mut self.settings.default_pin,
            SettingToggle::CloseToQuit => &mut self.settings.close_to_quit,
            SettingToggle::SpawnNearCursor => &mut self.settings.spawn_near_cursor,
            SettingToggle::SpawnCompact => &mut self.settings.spawn_compact,
        };

        *value = !*value;

        self.persist();
    }

    pub fn is_enabled(&self, setting: SettingToggle) -> bool {
        match setting {
            SettingToggle::DefaultPin => self.settings.default_pin,
            SettingToggle::CloseToQuit => self.settings.close_to_quit,
            SettingToggle::SpawnNearCursor => self.settings.spawn_near_cursor,
            SettingToggle::SpawnCompact => self.settings.spawn_compact,
        }
    }

    pub fn change_hotkey(&mut self, hotkey: Hotkey, window: &Window) {
        let previous = self.settings.hotkey;

        if previous == hotkey {
            return;
        }

        self.settings_error = None;

        if self.settings.hotkey_enabled {
            if !self.tray_available {
                self.settings_error = Some("System tray is unavailable.".into());

                return;
            }

            unregister_hotkey(window);

            if !register_hotkey(window, hotkey) {
                self.hotkey_registered = register_hotkey(window, previous);

                self.settings_error = Some(
                    if self.hotkey_registered {
                        "Shortcut unavailable. Previous shortcut retained."
                    } else {
                        "Failed to restore the previous shortcut."
                    }
                    .into(),
                );

                return;
            }

            self.hotkey_registered = true;
        }

        self.settings.hotkey = hotkey;

        self.persist();
    }

    pub fn toggle_hotkey(&mut self, window: &Window) {
        self.settings_error = None;

        if self.settings.hotkey_enabled {
            unregister_hotkey(window);

            self.hotkey_registered = false;
            self.settings.hotkey_enabled = false;
        } else {
            if !self.tray_available {
                self.settings_error = Some("System tray is unavailable.".into());

                return;
            }

            if !register_hotkey(window, self.settings.hotkey) {
                self.settings_error = Some("Shortcut is already in use or unavailable.".into());

                return;
            }

            self.hotkey_registered = true;
            self.settings.hotkey_enabled = true;
        }

        self.persist();
    }

    pub fn apply_appearance(&self, window: Option<&mut Window>, cx: &mut App) {
        PeeholeTheme::apply(&self.settings.appearance, window, cx);
    }

    pub fn set_theme(&mut self, theme: AppTheme, window: &mut Window, cx: &mut App) {
        if self.settings.appearance.theme == theme {
            return;
        }

        self.settings_error = None;
        self.settings.appearance.theme = theme;

        self.apply_appearance(Some(window), cx);
        self.persist();
    }

    pub fn set_accent(&mut self, accent: AccentColor, window: &mut Window, cx: &mut App) {
        if self.settings.appearance.accent == accent {
            return;
        }

        self.settings_error = None;
        self.settings.appearance.accent = accent;

        self.apply_appearance(Some(window), cx);
        self.persist();
    }

    pub fn toggle_animations(&mut self, window: &mut Window, cx: &mut App) {
        self.settings_error = None;

        self.settings.appearance.animations = !self.settings.appearance.animations;

        self.apply_appearance(Some(window), cx);
        self.persist();
    }

    pub fn set_animation_speed(
        &mut self,
        speed: AnimationSpeed,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.settings.appearance.animation_speed == speed {
            return;
        }

        self.settings_error = None;
        self.settings.appearance.animation_speed = speed;

        self.apply_appearance(Some(window), cx);
        self.persist();
    }
}
