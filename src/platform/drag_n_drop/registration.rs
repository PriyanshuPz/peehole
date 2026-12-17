use windows::Win32::{
    Foundation::{DRAGDROP_E_NOTREGISTERED, HWND},
    System::Ole::{IDropTarget, RegisterDragDrop, RevokeDragDrop},
};

use windows_core::Result;

use super::{DropContent, ole::OleGuard, target::create_drop_target};

pub struct DropRegistration {
    hwnd: HWND,
    _target: IDropTarget,
    _ole: OleGuard,
}

impl DropRegistration {
    pub fn new(hwnd: HWND, on_drop: impl Fn(DropContent) + Send + Sync + 'static) -> Result<Self> {
        let ole = OleGuard::new()?;
        let target = create_drop_target(on_drop);

        unsafe {
            // Remove GPUI's existing native drop target.
            match RevokeDragDrop(hwnd) {
                Ok(()) => {}

                Err(error) if error.code() == DRAGDROP_E_NOTREGISTERED => {}

                Err(error) => return Err(error),
            }

            // Register Peehole's native drop target.
            RegisterDragDrop(hwnd, &target)?;
        }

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
            let _ = RevokeDragDrop(self.hwnd);
        }
    }
}
