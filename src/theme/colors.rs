use gpui::Hsla;

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub surface_active: Hsla,

    pub foreground: Hsla,
    pub foreground_muted: Hsla,
    pub foreground_subtle: Hsla,

    pub border: Hsla,
    pub border_hover: Hsla,

    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub selection: Hsla,
    pub selection_border: Hsla,

    pub danger: Hsla,
    pub success: Hsla,
    pub warning: Hsla,

    pub overlay: Hsla,
}
