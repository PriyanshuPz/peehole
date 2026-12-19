use gpui::{Styled, Svg, px, rgb, svg};
use std::path::Path;

use crate::theme::colors::ThemeColors;

pub fn item_icon(path: &Path, colors: ThemeColors, is_dark: bool) -> Svg {
    let (icon, dark_color, light_color) = if path.is_dir() {
        ("folder", 0xeab308, 0xca8a04)
    } else {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        match extension.as_str() {
            // Images
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "ico" | "heic" | "tiff" => {
                ("image", 0xa78bfa, 0x7c3aed)
            }

            // Source code
            "rs" | "go" | "c" | "cpp" | "h" | "hpp" | "py" | "js" | "ts" | "jsx" | "tsx"
            | "html" | "css" | "java" | "dart" | "json" | "toml" | "yaml" | "yml" | "xml"
            | "sh" | "ps1" | "sql" => ("file-code", 0x60a5fa, 0x2563eb),

            // PDF
            "pdf" => ("pdf", 0xf87171, 0xdc2626),

            // Documents
            "txt" | "md" | "doc" | "docx" | "rtf" | "odt" | "csv" | "xls" | "xlsx" | "ppt"
            | "pptx" => ("file-text", 0x94a3b8, 0x64748b),

            // Archives
            "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "iso" => {
                ("archive", 0xd4a373, 0x92400e)
            }

            // Audio
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "opus" => {
                ("music", 0x4ade80, 0x16a34a)
            }

            // Video
            "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "m4v" => ("video", 0xf472b6, 0xdb2777),

            // Generic file
            _ => {
                return svg_icon("file")
                    .size(px(36.0))
                    .text_color(colors.foreground_muted);
            }
        }
    };

    let color = if is_dark { dark_color } else { light_color };

    svg_icon(icon).size(px(36.0)).text_color(rgb(color))
}

pub fn svg_icon(icon: &str) -> Svg {
    svg().path(format!("icons/{icon}.svg")).size(px(16.0))
}
