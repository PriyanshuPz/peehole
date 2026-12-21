pub mod colors;
mod presets;

use std::time::Duration;

use gpui::{App, Global, Window};
use gpui_component::{Theme, ThemeMode};

use crate::{
    models::appearance::{AccentColor, AppTheme, AppearanceSettings},
    platform::appearance::{system_accent_color, system_animations_enabled, system_is_dark},
};

use colors::ThemeColors;
use presets::resolve_colors;

pub struct PeeholeTheme {
    pub colors: ThemeColors,
    pub appearance: AppearanceSettings,
    pub resolved_theme: AppTheme,
    pub _resolved_accent: u32,
    pub animations_enabled: bool,
}

impl Global for PeeholeTheme {}

impl PeeholeTheme {
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn resolve(appearance: &AppearanceSettings) -> Self {
        let resolved_theme = match appearance.theme {
            AppTheme::System => {
                if system_is_dark() {
                    AppTheme::Dark
                } else {
                    AppTheme::Light
                }
            }

            theme => theme,
        };

        let _resolved_accent = match appearance.accent {
            AccentColor::System => system_accent_color(),
            AccentColor::Custom(color) => color & 0xffffff,
        };

        Self {
            colors: resolve_colors(resolved_theme, _resolved_accent),

            appearance: appearance.clone(),
            resolved_theme,
            _resolved_accent,

            animations_enabled: appearance.animations && system_animations_enabled(),
        }
    }

    pub fn apply(appearance: &AppearanceSettings, window: Option<&mut Window>, cx: &mut App) {
        let theme = Self::resolve(appearance);

        let mode = match theme.resolved_theme {
            AppTheme::Light => ThemeMode::Light,
            _ => ThemeMode::Dark,
        };

        Theme::change(mode, window, cx);

        cx.set_global(theme);
    }

    pub fn duration(&self, milliseconds: u64) -> Duration {
        if !self.animations_enabled {
            return Duration::ZERO;
        }

        Duration::from_secs_f64(
            milliseconds as f64 / 1000.0 * self.appearance.animation_speed.multiplier() as f64,
        )
    }

    pub fn is_dark(&self) -> bool {
        self.resolved_theme != AppTheme::Light
    }
}
