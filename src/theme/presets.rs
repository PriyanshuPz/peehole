use gpui::{Hsla, rgb, rgba};

use crate::models::appearance::AppTheme;

use super::colors::ThemeColors;

pub fn resolve_colors(theme: AppTheme, accent: u32) -> ThemeColors {
    let accent = accent & 0xffffff;

    let (mut colors, background, surface, is_light) = match theme {
        AppTheme::Light => (light(), 0xf2f3f5, 0xffffff, true),

        AppTheme::Midnight => (midnight(), 0x111520, 0x1d2332, false),

        AppTheme::Oled => (oled(), 0x000000, 0x141416, false),

        AppTheme::Dark | AppTheme::System => (dark(), 0x1c1c1e, 0x29292c, false),
    };

    let accent = adaptive_accent(accent, background, surface, is_light);

    colors.accent = rgb(accent).into();
    colors.accent_foreground = contrast_color(accent);
    colors.selection_border = rgb(accent).into();

    // Subtle selection tint in light mode,
    // slightly stronger in dark themes.
    let selection_alpha = if is_light { 0x18 } else { 0x28 };

    colors.selection = rgba((accent << 8) | selection_alpha).into();

    colors
}

// --------------------------------------------------
// Colour utilities
// --------------------------------------------------

fn luminance(color: u32) -> f32 {
    fn linear(channel: u32) -> f32 {
        let value = channel as f32 / 255.0;

        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    let r = linear((color >> 16) & 0xff);
    let g = linear((color >> 8) & 0xff);
    let b = linear(color & 0xff);

    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast_ratio(a: u32, b: u32) -> f32 {
    let a = luminance(a);
    let b = luminance(b);

    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn contrast_color(color: u32) -> Hsla {
    if contrast_ratio(color, 0xffffff) >= contrast_ratio(color, 0x000000) {
        rgb(0xffffff).into()
    } else {
        rgb(0x000000).into()
    }
}

fn mix_color(from: u32, to: u32, amount: f32) -> u32 {
    let amount = amount.clamp(0.0, 1.0);

    let mix = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;

        (a + (b - a) * amount).round() as u32
    };

    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

fn adaptive_accent(accent: u32, background: u32, surface: u32, is_light: bool) -> u32 {
    const MIN_CONTRAST: f32 = 4.5;

    let target = if is_light { 0x000000 } else { 0xffffff };

    for step in 0..=100 {
        let amount = step as f32 / 100.0;
        let candidate = mix_color(accent, target, amount);

        if contrast_ratio(candidate, background) >= MIN_CONTRAST
            && contrast_ratio(candidate, surface) >= MIN_CONTRAST
        {
            return candidate;
        }
    }

    target
}

// --------------------------------------------------
// Dark
// --------------------------------------------------

fn dark() -> ThemeColors {
    ThemeColors {
        background: rgb(0x1c1c1e).into(),
        surface: rgb(0x29292c).into(),
        surface_hover: rgb(0x343438).into(),
        surface_active: rgb(0x414146).into(),

        foreground: rgb(0xf2f2f4).into(),
        foreground_muted: rgb(0xb0b0b7).into(),
        foreground_subtle: rgb(0x92929b).into(),

        border: rgb(0x3b3b40).into(),
        border_hover: rgb(0x53535b).into(),

        accent: rgb(0x60a5fa).into(),
        accent_foreground: rgb(0x000000).into(),

        selection: rgba(0x60a5fa28).into(),
        selection_border: rgb(0x60a5fa).into(),

        danger: rgb(0xff777b).into(),
        success: rgb(0x69cc92).into(),
        warning: rgb(0xe9bd70).into(),

        overlay: rgba(0x00000099).into(),
    }
}

// --------------------------------------------------
// Light
// --------------------------------------------------

fn light() -> ThemeColors {
    ThemeColors {
        background: rgb(0xf2f3f5).into(),
        surface: rgb(0xffffff).into(),
        surface_hover: rgb(0xe9ebef).into(),
        surface_active: rgb(0xdfe2e7).into(),

        foreground: rgb(0x202124).into(),
        foreground_muted: rgb(0x5f636b).into(),
        foreground_subtle: rgb(0x747982).into(),

        border: rgb(0xdfe1e6).into(),
        border_hover: rgb(0xbfc4cd).into(),

        accent: rgb(0x0067c0).into(),
        accent_foreground: rgb(0xffffff).into(),

        selection: rgba(0x0067c018).into(),
        selection_border: rgb(0x0067c0).into(),

        danger: rgb(0xc42b32).into(),
        success: rgb(0x187842).into(),
        warning: rgb(0x946000).into(),

        overlay: rgba(0x161b264d).into(),
    }
}

// --------------------------------------------------
// Midnight
// --------------------------------------------------

fn midnight() -> ThemeColors {
    ThemeColors {
        background: rgb(0x111520).into(),
        surface: rgb(0x1d2332).into(),
        surface_hover: rgb(0x293144).into(),
        surface_active: rgb(0x343e53).into(),

        foreground: rgb(0xedf0f8).into(),
        foreground_muted: rgb(0xb1bbd0).into(),
        foreground_subtle: rgb(0x929fb9).into(),

        border: rgb(0x30394c).into(),
        border_hover: rgb(0x49566e).into(),

        overlay: rgba(0x05081199).into(),

        ..dark()
    }
}

// --------------------------------------------------
// OLED
// --------------------------------------------------

fn oled() -> ThemeColors {
    ThemeColors {
        background: rgb(0x000000).into(),
        surface: rgb(0x141416).into(),
        surface_hover: rgb(0x202024).into(),
        surface_active: rgb(0x2c2c30).into(),

        foreground: rgb(0xf5f5f7).into(),
        foreground_muted: rgb(0xb3b3ba).into(),
        foreground_subtle: rgb(0x93939b).into(),

        border: rgb(0x29292e).into(),
        border_hover: rgb(0x424249).into(),

        overlay: rgba(0x000000b3).into(),

        ..dark()
    }
}
