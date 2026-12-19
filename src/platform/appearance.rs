
use windows::UI::ViewManagement::{UIColorType, UISettings};

pub const DEFAULT_ACCENT: u32 = 0x0078D4;

fn get_color(color_type: UIColorType) -> Option<u32> {
    let settings = UISettings::new().ok()?;
    let color = settings.GetColorValue(color_type).ok()?;

    Some(
        ((color.R as u32) << 16)
            | ((color.G as u32) << 8)
            | color.B as u32,
    )
}

pub fn system_accent_color() -> u32 {
    get_color(UIColorType::Accent)
        .unwrap_or(DEFAULT_ACCENT)
}

pub fn system_is_dark() -> bool {
    let Some(color) = get_color(UIColorType::Background) else {
        return true;
    };

    let r = ((color >> 16) & 0xff) as f32;
    let g = ((color >> 8) & 0xff) as f32;
    let b = (color & 0xff) as f32;

    let brightness = r * 0.299 + g * 0.587 + b * 0.114;

    brightness < 128.0
}

pub fn system_animations_enabled() -> bool {
    UISettings::new()
        .and_then(|settings| settings.AnimationsEnabled())
        .unwrap_or(true)
}