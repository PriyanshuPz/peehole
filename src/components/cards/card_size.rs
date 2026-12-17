pub const CELL_WIDTH: f32 = 156.0;
pub const FULL_WIDTH: f32 = 320.0;
pub const GAP: f32 = 8.0;

pub const FILE_HEIGHT: f32 = 156.0;

pub fn text_card_size(count: usize) -> (f32, f32, usize) {
    match count {
        0..=40 => (156.0, 74.0, 40),
        41..=100 => (156.0, 156.0, 100),
        101..=180 => (320.0, 156.0, 180),
        181..=300 => (156.0, 320.0, 300),
        301..=500 => (320.0, 238.0, 500),
        _ => (320.0, 320.0, 700),
    }
}
