use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppTheme {
    #[default]
    System,
    Light,
    Dark,
    Midnight,
    Oled,
}

impl AppTheme {
    pub const ALL: [Self; 5] = [
        Self::System,
        Self::Light,
        Self::Dark,
        Self::Midnight,
        Self::Oled,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::Midnight => "Midnight",
            Self::Oled => "OLED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AccentColor {
    #[default]
    System,
    Custom(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AnimationSpeed {
    Fast,
    #[default]
    Normal,
    Relaxed,
}

impl AnimationSpeed {
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Fast => 0.65,
            Self::Normal => 1.0,
            Self::Relaxed => 1.5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme: AppTheme,
    pub accent: AccentColor,
    pub animations: bool,
    pub animation_speed: AnimationSpeed,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: AppTheme::System,
            accent: AccentColor::System,
            animations: true,
            animation_speed: AnimationSpeed::Normal,
        }
    }
}
