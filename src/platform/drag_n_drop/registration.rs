use windows::Win32::{
    Foundation::{DRAGDROP_E_NOTREGISTERED, HWND},
    System::Ole::{IDropTarget, RegisterDragDrop, RevokeDragDrop},
};

use crate::{
    error::{AppResult, report_error},
    platform::drag_n_drop::target::create_drop_target,
};

use super::{DropContent, ole::OleGuard};

pub struct DropRegistration {
    hwnd: HWND,
    _target: IDropTarget,
    _ole: OleGuard,
}

impl DropRegistration {
    pub fn new(
        hwnd: HWND,
        on_drop: impl Fn(DropContent) + Send + Sync + 'static,
    ) -> AppResult<Self> {
        let ole = OleGuard::new()?;
        let target = create_drop_target(on_drop);

        unsafe {
            // Remove GPUI's existing native drop target.
            match RevokeDragDrop(hwnd) {
                Ok(()) => {
                    tracing::debug!("Existing native drop target revoked");
                }

                Err(error) if error.code() == DRAGDROP_E_NOTREGISTERED => {
                    tracing::debug!("No existing native drop target");
                }

                Err(error) => {
                    return Err(error.into());
                }
            }

            RegisterDragDrop(hwnd, &target)?;
        }

        tracing::debug!("Native OLE drop target registered");

        Ok(Self {
            hwnd,
            _target: target,
            _ole: ole,
        })
    }
}

impl Drop for DropRegistration {
    fn drop(&mut self) {
        unsafe {
            match RevokeDragDrop(self.hwnd) {
                Ok(()) => {
                    tracing::debug!("Native OLE drop target revoked");
                }

                Err(error) if error.code() == DRAGDROP_E_NOTREGISTERED => {
                    tracing::debug!("Native drop target already revoked");
                }

                Err(error) => {
                    report_error("drag.drop_target.revoke", &error.into());
                }
            }
        }
    }
}
