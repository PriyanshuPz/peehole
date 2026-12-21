use std::{path::PathBuf, sync::Mutex};

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostMessageW, WM_APP},
};

use super::{DragMode, drag_files, drag_text};

pub const WM_NATIVE_DRAG: u32 = WM_APP + 2;

pub enum DragRequest {
    Files(Vec<PathBuf>, DragMode),
    Text(String, DragMode),
}

static PENDING_DRAG: Mutex<Option<DragRequest>> = Mutex::new(None);

pub fn request_drag(hwnd: HWND, request: DragRequest) {
    {
        let Ok(mut pending) = PENDING_DRAG.lock() else {
            return;
        };

        if pending.is_some() {
            return;
        }

        *pending = Some(request);
    }

    let result = unsafe { PostMessageW(Some(hwnd), WM_NATIVE_DRAG, WPARAM(0), LPARAM(0)) };

    if let Err(err) = result {
        if let Ok(mut pending) = PENDING_DRAG.lock() {
            pending.take();
        }

        eprintln!("Failed to post drag request: {err}");
    }
}

pub fn execute_pending_drag() {
    let request = {
        let Ok(mut pending) = PENDING_DRAG.lock() else {
            return;
        };

        pending.take()
    };

    let result = match request {
        Some(DragRequest::Files(paths, mode)) => drag_files(&paths, mode),

        Some(DragRequest::Text(text, mode)) => drag_text(&text, mode),

        None => return,
    };

    if let Err(err) = result {
        eprintln!("Native drag failed: {err}");
    }
}
