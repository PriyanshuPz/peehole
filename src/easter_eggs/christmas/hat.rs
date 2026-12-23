use windows::Win32::Foundation::RECT;

const HAT_WIDTH: f32 = 96.0;
const HAT_HEIGHT: f32 = 90.0;

const OFFSET_X: f32 = -24.0;
const OFFSET_Y: f32 = -56.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HatBounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl HatBounds {
    pub fn from_owner(rect: RECT, scale: f32) -> Self {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };

        Self {
            x: rect.left + (OFFSET_X * scale).round() as i32,
            y: rect.top + (OFFSET_Y * scale).round() as i32,
            width: (HAT_WIDTH * scale).round() as i32,
            height: (HAT_HEIGHT * scale).round() as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner_rect() -> RECT {
        RECT {
            left: 200,
            top: 200,
            right: 700,
            bottom: 700,
        }
    }

    #[test]
    fn default_scale() {
        let bounds = HatBounds::from_owner(owner_rect(), 1.0);

        assert_eq!(
            bounds,
            HatBounds {
                x: 176,
                y: 144,
                width: 96,
                height: 90,
            }
        );
    }

    #[test]
    fn high_dpi_scale() {
        let bounds = HatBounds::from_owner(owner_rect(), 1.5);

        assert_eq!(
            bounds,
            HatBounds {
                x: 164,
                y: 116,
                width: 144,
                height: 135,
            }
        );
    }

    #[test]
    fn invalid_scale() {
        for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                HatBounds::from_owner(owner_rect(), scale),
                HatBounds::from_owner(owner_rect(), 1.0),
            );
        }
    }

    #[test]
    fn secondary_monitor() {
        let rect = RECT {
            left: -800,
            top: 100,
            right: -300,
            bottom: 600,
        };

        let bounds = HatBounds::from_owner(rect, 1.0);

        assert_eq!(bounds.x, -824);
        assert_eq!(bounds.y, 44);
    }
}
