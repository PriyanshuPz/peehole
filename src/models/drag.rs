use gpui::{Pixels, Point};
use uuid::Uuid;

pub const DRAG_THRESHOLD: f32 = 5.0;

#[derive(Debug, Clone, Copy)]
pub struct PendingDrag {
    pub item_id: Uuid,
    pub origin: Point<Pixels>,
}

impl PendingDrag {
    pub fn new(item_id: Uuid, origin: Point<Pixels>) -> Self {
        Self { item_id, origin }
    }

    pub fn threshold_reached(&self, position: Point<Pixels>) -> bool {
        let dx = f32::from(position.x - self.origin.x);
        let dy = f32::from(position.y - self.origin.y);

        dx * dx + dy * dy >= DRAG_THRESHOLD * DRAG_THRESHOLD
    }
}
