use gpui::{App, Window};

use crate::{
    error::{AppError, AppResult},
    models::{
        appearance::{AccentColor, AnimationSpeed, AppTheme},
        settings::{Hotkey, SearchAction, SearchTarget, Settings, UpdateSettings},
    },
    platform::{
        hotkey::{register_hotkey, unregister_hotkey},
        tray::init_tray,
        window::{is_window_pinned, set_window_pin, toggle_window_pin},
    },
    storage::save_settings,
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
}

impl SettingsState {
    pub fn new(settings: Settings) -> Self {
        Self {
            is_pinned_top: false,
            tray_available: false,
            hotkey_registered: false,
            settings,
            updates: UpdateSettings::default(),
        }
    }

    pub fn init_tray(&mut self, window: &Window) -> AppResult<()> {
        self.tray_available = false;

        init_tray(window)?;

        self.tray_available = true;

        Ok(())
    }

    pub fn init_hotkey(&mut self, window: &Window) -> AppResult<()> {
        if !self.settings.hotkey_enabled || self.hotkey_registered {
            return Ok(());
        }

        if !self.tray_available {
            return Err(AppError::TrayUnavailable);
        }

        register_hotkey(window, self.settings.hotkey)?;

        self.hotkey_registered = true;

        tracing::info!(
            hotkey = ?self.settings.hotkey,
            "Global shortcut initialized"
        );

        Ok(())
    }

    pub fn init_pin(&mut self, window: &Window) -> AppResult<()> {
        set_window_pin(window, self.settings.default_pin)?;

        self.sync_pin(window)
    }

    pub fn sync_pin(&mut self, window: &Window) -> AppResult<()> {
        self.is_pinned_top = is_window_pinned(window)?;

        Ok(())
    }

    pub fn toggle_pin(&mut self, window: &Window) -> AppResult<()> {
        match toggle_window_pin(window) {
            Ok(pinned) => {
                self.is_pinned_top = pinned;

                tracing::debug!(pinned, "Window pin state changed");

                Ok(())
            }

            Err(error) => {
                if let Err(sync_error) = self.sync_pin(window) {
                    crate::error::report_error("window.pin.recover", &sync_error);
                }

                Err(error)
            }
        }
    }

    pub fn toggle_easter_eggs(&mut self) -> AppResult<()> {
        self.settings.disable_easter_eggs = !self.settings.disable_easter_eggs;

        tracing::debug!(
            disabled = self.settings.disable_easter_eggs,
            "Easter egg preference changed"
        );

        self.persist()
    }
    // Persistence

    pub fn persist(&self) -> AppResult<()> {
        save_settings(&self.settings)
    }

    // Window settings

    pub fn toggle(&mut self, setting: SettingToggle) -> AppResult<()> {
        let value = match setting {
            SettingToggle::DefaultPin => &mut self.settings.default_pin,

            SettingToggle::CloseToQuit => &mut self.settings.close_to_quit,

            SettingToggle::SpawnNearCursor => &mut self.settings.spawn_near_cursor,

            SettingToggle::SpawnCompact => &mut self.settings.spawn_compact,
        };

        *value = !*value;

        tracing::debug!(
            setting = ?setting,
            enabled = *value,
            "Setting changed"
        );

        self.persist()
    }

    pub fn is_enabled(&self, setting: SettingToggle) -> bool {
        match setting {
            SettingToggle::DefaultPin => self.settings.default_pin,
            SettingToggle::CloseToQuit => self.settings.close_to_quit,
            SettingToggle::SpawnNearCursor => self.settings.spawn_near_cursor,
            SettingToggle::SpawnCompact => self.settings.spawn_compact,
        }
    }

    pub fn change_hotkey(&mut self, hotkey: Hotkey, window: &Window) -> AppResult<()> {
        let previous = self.settings.hotkey;

        if previous == hotkey {
            return Ok(());
        }

        if self.settings.hotkey_enabled {
            if !self.tray_available {
                return Err(AppError::TrayUnavailable);
            }

            let was_registered = self.hotkey_registered;

            if was_registered {
                unregister_hotkey(window)?;

                self.hotkey_registered = false;
            }

            if let Err(error) = register_hotkey(window, hotkey) {
                if was_registered {
                    match register_hotkey(window, previous) {
                        Ok(()) => {
                            self.hotkey_registered = true;

                            tracing::info!(
                                hotkey = ?previous,
                                "Previous shortcut restored"
                            );
                        }

                        Err(restore_error) => {
                            self.hotkey_registered = false;

                            crate::error::report_error("hotkey.register", &error);

                            crate::error::report_error("hotkey.restore", &restore_error);

                            return Err(AppError::HotkeyRestore);
                        }
                    }
                }

                return Err(error);
            }

            self.hotkey_registered = true;
        }

        self.settings.hotkey = hotkey;

        tracing::info!(
            previous = ?previous,
            current = ?hotkey,
            registered = self.hotkey_registered,
            "Global shortcut changed"
        );

        self.persist()
    }

    pub fn toggle_hotkey(&mut self, window: &Window) -> AppResult<()> {
        if self.settings.hotkey_enabled {
            if self.hotkey_registered {
                unregister_hotkey(window)?;
            }

            self.hotkey_registered = false;
            self.settings.hotkey_enabled = false;

            tracing::info!("Global shortcut disabled");
        } else {
            if !self.tray_available {
                return Err(AppError::TrayUnavailable);
            }

            register_hotkey(window, self.settings.hotkey)?;

            self.hotkey_registered = true;
            self.settings.hotkey_enabled = true;

            tracing::info!(
                hotkey = ?self.settings.hotkey,
                "Global shortcut enabled"
            );
        }

        self.persist()
    }
    // Appearance settings

    pub fn apply_appearance(&self, window: Option<&mut Window>, cx: &mut App) {
        PeeholeTheme::apply(&self.settings.appearance, window, cx);
    }

    pub fn set_theme(
        &mut self,
        theme: AppTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AppResult<()> {
        if self.settings.appearance.theme == theme {
            return Ok(());
        }

        self.settings.appearance.theme = theme;

        self.apply_appearance(Some(window), cx);

        tracing::debug!(
            theme = ?theme,
            "Application theme changed"
        );

        self.persist()
    }

    pub fn set_accent(
        &mut self,
        accent: AccentColor,
        window: &mut Window,
        cx: &mut App,
    ) -> AppResult<()> {
        if self.settings.appearance.accent == accent {
            return Ok(());
        }

        self.settings.appearance.accent = accent;

        self.apply_appearance(Some(window), cx);

        tracing::debug!("Application accent changed");

        self.persist()
    }

    pub fn toggle_animations(&mut self, window: &mut Window, cx: &mut App) -> AppResult<()> {
        self.settings.appearance.animations = !self.settings.appearance.animations;

        self.apply_appearance(Some(window), cx);

        tracing::debug!(
            enabled = self.settings.appearance.animations,
            "Animation setting changed"
        );

        self.persist()
    }

    pub fn set_animation_speed(
        &mut self,
        speed: AnimationSpeed,
        window: &mut Window,
        cx: &mut App,
    ) -> AppResult<()> {
        if self.settings.appearance.animation_speed == speed {
            return Ok(());
        }

        self.settings.appearance.animation_speed = speed;

        self.apply_appearance(Some(window), cx);

        tracing::debug!(
            speed = ?speed,
            "Animation speed changed"
        );

        self.persist()
    }

    // Search settings

    pub fn set_search_action(
        &mut self,
        target: SearchTarget,
        action: SearchAction,
    ) -> AppResult<()> {
        let previous = self.settings.search_actions.get(target);

        if previous == action {
            return Ok(());
        }

        self.settings.search_actions.set(target, action);

        if let Err(error) = self.persist() {
            self.settings.search_actions.set(target, previous);

            return Err(error);
        }

        tracing::debug!(
            target = ?target,
            previous = ?previous,
            action = ?action,
            "Search action changed"
        );

        Ok(())
    }

    pub fn search_action(&self, target: SearchTarget) -> SearchAction {
        self.settings.search_actions.get(target)
    }
}
