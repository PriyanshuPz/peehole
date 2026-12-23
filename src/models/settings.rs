use serde::{Deserialize, Serialize};

use crate::models::appearance::AppearanceSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub default_pin: bool,
    pub close_to_quit: bool,
    pub spawn_near_cursor: bool,
    pub hotkey_enabled: bool,
    pub hotkey: Hotkey,
    pub spawn_compact: bool,
    pub appearance: AppearanceSettings,
    #[serde(default)]
    pub disable_easter_eggs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hotkey {
    CtrlShiftSpace,
    CtrlAltSpace,
    CtrlAltP,
}

impl Hotkey {
    pub const ALL: [Self; 3] = [Self::CtrlShiftSpace, Self::CtrlAltSpace, Self::CtrlAltP];

    pub fn label(self) -> &'static str {
        match self {
            Self::CtrlShiftSpace => "Ctrl + Shift + Space",
            Self::CtrlAltSpace => "Ctrl + Alt + Space",
            Self::CtrlAltP => "Ctrl + Alt + P",
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_pin: true,
            close_to_quit: false,
            spawn_near_cursor: false,
            hotkey_enabled: true,
            hotkey: Hotkey::CtrlShiftSpace,
            spawn_compact: true,
            appearance: AppearanceSettings::default(),
            disable_easter_eggs: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Preview,
}

impl UpdateChannel {
    pub const ALL: [Self; 2] = [Self::Stable, Self::Preview];

    pub fn label(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Preview => "Preview",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    pub automatic_check: bool,
    pub channel: UpdateChannel,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            automatic_check: true,
            channel: UpdateChannel::Stable,
        }
    }
}
