use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::updater::state::UpdateState;

#[derive(Default)]
pub struct UpdatesState {
    pub status: UpdateState,
    pub task: Option<gpui::Task<()>>,
    pub cancellation: Option<Arc<AtomicBool>>,
}

impl UpdatesState {
    pub fn cancel(&self) {
        if let Some(token) = &self.cancellation {
            token.store(true, Ordering::Relaxed);
        }
    }
}

impl Drop for UpdatesState {
    fn drop(&mut self) {
        self.cancel();
    }
}
