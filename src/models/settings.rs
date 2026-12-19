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
        }
    }
}
