use std::path::PathBuf;

use gpui::{Pixels, Point, Task, Window};
use uuid::Uuid;

use crate::{
    models::drag::PendingDrag,
    platform::{
        drag_n_drop::{DragMode, DropContent, DropRegistration},
        window::register_drop_target,
    },
};

#[derive(Default)]
pub struct DragState {
    pending: Option<PendingDrag>,
    registration: Option<DropRegistration>,
    task: Option<Task<()>>,
}

impl DragState {
    pub fn begin(&mut self, id: Uuid, position: Point<Pixels>) {
        self.pending = Some(PendingDrag::new(id, position));
    }

    pub fn cancel(&mut self) {
        self.pending = None;
    }

    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub fn is_registered(&self) -> bool {
        self.registration.is_some()
    }

    pub fn take_ready(&mut self, position: Point<Pixels>) -> Option<Uuid> {
        let pending = self.pending.as_ref()?;

        if !pending.threshold_reached(position) {
            return None;
        }

        self.pending.take().map(|pending| pending.item_id)
    }

    pub fn register(
        &mut self,
        window: &Window,
        on_drop: impl Fn(DropContent) + Send + Sync + 'static,
    ) -> bool {
        if self.is_registered() {
            return false;
        }

        match register_drop_target(window, on_drop) {
            Ok(registration) => {
                self.registration = Some(registration);
                true
            }

            Err(err) => {
                eprintln!("Failed to register drop target: {err}");
                false
            }
        }
    }

    pub fn set_task(&mut self, task: Task<()>) {
        self.task = Some(task);
    }

    pub fn drag_files(paths: &[PathBuf], mode: DragMode) {
        if let Err(err) = crate::platform::drag_n_drop::drag_files(paths, mode) {
            eprintln!("Failed to drag files: {err}");
        }
    }

    pub fn drag_text(text: &str, mode: DragMode) {
        if let Err(err) = crate::platform::drag_n_drop::drag_text(text, mode) {
            eprintln!("Failed to drag text: {err}");
        }
    }
}
