pub const MIN_CELL_WIDTH: f32 = 156.0;
pub const GAP: f32 = 8.0;
pub const PADDING: f32 = 12.0;

pub const MIN_TEXT_HEIGHT: f32 = 74.0;
pub const MAX_TEXT_HEIGHT: f32 = 320.0;
pub const MAX_TEXT_PREVIEW: usize = 700;

#[derive(Debug, Clone, Copy)]
pub struct GridLayout {
    pub columns: usize,
    pub column_width: f32,
    pub available_width: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct CardSize {
    pub width: f32,
    pub height: f32,
    pub full_width: bool,
    pub preview_limit: usize,
}

impl GridLayout {
    pub fn new(viewport_width: f32) -> Self {
        let available_width = (viewport_width - PADDING * 2.0).max(1.0);

        let columns = ((available_width + GAP) / (MIN_CELL_WIDTH + GAP))
            .floor()
            .max(1.0) as usize;

        let column_width = (available_width - GAP * (columns - 1) as f32) / columns as f32;

        Self {
            columns,
            column_width,
            available_width,
        }
    }

    pub fn file_size(&self) -> CardSize {
        CardSize {
            width: self.column_width,
            height: self.column_width,
            full_width: false,
            preview_limit: 0,
        }
    }

    pub fn text_size(&self, text: &str) -> CardSize {
        let count = text.chars().count();

        let full_width = self.columns > 1 && count > 300;

        let width = if full_width {
            self.available_width
        } else {
            self.column_width
        };

        // Estimated text metrics.
        const CHAR_WIDTH: f32 = 7.0;
        const LINE_HEIGHT: f32 = 20.0;
        const HORIZONTAL_PADDING: f32 = 16.0;
        const VERTICAL_OVERHEAD: f32 = 40.0;

        let chars_per_line = ((width - HORIZONTAL_PADDING) / CHAR_WIDTH).floor().max(1.0) as usize;

        let max_lines = ((MAX_TEXT_HEIGHT - VERTICAL_OVERHEAD) / LINE_HEIGHT)
            .floor()
            .max(1.0) as usize;

        let preview_limit = (chars_per_line * max_lines).min(MAX_TEXT_PREVIEW);

        let preview: String = text.chars().take(preview_limit).collect();

        let lines: usize = preview
            .split('\n')
            .map(|line| line.chars().count().div_ceil(chars_per_line).max(1))
            .sum();

        let height = (lines as f32 * LINE_HEIGHT + VERTICAL_OVERHEAD)
            .clamp(MIN_TEXT_HEIGHT, MAX_TEXT_HEIGHT);

        CardSize {
            width,
            height,
            full_width,
            preview_limit,
        }
    }
}
