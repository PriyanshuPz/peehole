use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use gpui::Task;

use crate::updater::{installation::InstallationType, state::UpdateState};

#[derive(Default)]
pub struct UpdatesState {
    pub status: UpdateState,
    pub task: Option<Task<()>>,
    pub installation: Option<InstallationType>,
    cancellation: Option<Arc<AtomicBool>>,
}

impl UpdatesState {
    pub fn begin_download(&mut self) -> Arc<AtomicBool> {
        self.cancel();

        let token = Arc::new(AtomicBool::new(false));

        self.cancellation = Some(token.clone());

        token
    }

    pub fn finish_download(&mut self) {
        self.cancellation = None;
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation
            .as_ref()
            .is_some_and(|token| token.load(Ordering::Relaxed))
    }

    pub fn can_cancel(&self) -> bool {
        self.status.can_cancel() && self.cancellation.is_some() && !self.is_cancelled()
    }

    pub fn cancel(&self) -> bool {
        self.cancellation
            .as_ref()
            .is_some_and(|token| !token.swap(true, Ordering::Relaxed))
    }

    pub fn is_installed(&self) -> bool {
        matches!(self.installation, Some(InstallationType::Installed { .. }))
    }

    pub fn is_portable(&self) -> bool {
        matches!(self.installation, Some(InstallationType::Portable))
    }
}

impl Drop for UpdatesState {
    fn drop(&mut self) {
        if self.cancel() {
            tracing::debug!("Cancelling active update download during shutdown");
        }
    }
}
