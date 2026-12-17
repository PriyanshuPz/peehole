use gpui::{Styled, Svg, px, rgb, svg};
use std::path::Path;

pub fn item_icon(path: &Path) -> Svg {
    let (icon, color) = if path.is_dir() {
        ("folder", 0xeab308)
    } else {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        match extension.as_str() {
            // Images
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "ico" | "heic" | "tiff" => {
                ("image", 0xa78bfa)
            }

            // Source code
            "rs" | "go" | "c" | "cpp" | "h" | "hpp" | "py" | "js" | "ts" | "jsx" | "tsx"
            | "html" | "css" | "java" | "dart" | "json" | "toml" | "yaml" | "yml" | "xml"
            | "sh" | "ps1" | "sql" => ("file-code", 0x60a5fa),

            // PDF
            "pdf" => ("pdf", 0xf87171),

            // Documents
            "txt" | "md" | "doc" | "docx" | "rtf" | "odt" | "csv" | "xls" | "xlsx" | "ppt"
            | "pptx" => ("file-text", 0x94a3b8),

            // Archives
            "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "iso" => ("archive", 0xd4a373),

            // Audio
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "opus" => ("music", 0x4ade80),

            // Video
            "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "m4v" => ("video", 0xf472b6),

            // Fallback
            _ => ("file", 0xaaaaaa),
        }
    };

    svg()
        .path(format!("icons/{icon}.svg"))
        .size(px(36.0))
        .text_color(rgb(color))
}

pub fn svg_icon(icon: &str) -> Svg {
    let color = 0xaaaaaa;
    svg()
        .path(format!("icons/{icon}.svg"))
        .size(px(36.0))
        .text_color(rgb(color))
}
