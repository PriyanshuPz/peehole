use serde::{Deserialize, Serialize};

use crate::models::item::{Item, ItemContent};
use std::path::Path;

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

    #[serde(default)]
    pub search_actions: SearchActions,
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
            search_actions: SearchActions::default(),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchAction {
    Open,
    Copy,
    Drag,
}

impl SearchAction {
    pub const ALL: [Self; 3] = [Self::Open, Self::Copy, Self::Drag];

    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Copy => "Copy to clipboard",
            Self::Drag => "Start drag",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchActions {
    pub text: SearchAction,
    pub executable: SearchAction,
    pub file: SearchAction,
}

impl Default for SearchActions {
    fn default() -> Self {
        Self {
            text: SearchAction::Copy,
            executable: SearchAction::Open,
            file: SearchAction::Drag,
        }
    }
}

impl SearchActions {
    pub fn resolve(&self, item: &Item) -> SearchAction {
        match &item.content {
            ItemContent::Text { .. } => self.text,

            ItemContent::File { path } => {
                let is_executable = Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));

                if is_executable {
                    self.executable
                } else {
                    self.file
                }
            }
        }
    }
    pub fn get(&self, target: SearchTarget) -> SearchAction {
        match target {
            SearchTarget::Text => self.text,
            SearchTarget::Executable => self.executable,
            SearchTarget::File => self.file,
        }
    }

    pub fn set(&mut self, target: SearchTarget, action: SearchAction) {
        match target {
            SearchTarget::Text => self.text = action,
            SearchTarget::Executable => self.executable = action,
            SearchTarget::File => self.file = action,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchTarget {
    Text,
    Executable,
    File,
}
