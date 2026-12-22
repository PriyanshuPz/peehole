use std::{path::PathBuf, sync::Mutex};

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostMessageW, WM_APP},
};

use crate::{
    error::{AppError, AppResult},
    platform::events,
};

use super::{DragMode, drag_files, drag_text};

pub const WM_NATIVE_DRAG: u32 = WM_APP + 2;

pub enum DragRequest {
    Files(Vec<PathBuf>, DragMode),
    Text(String, DragMode),
}

enum NativeDragState {
    Idle,
    Pending(DragRequest),
    Executing,
}

static DRAG_STATE: Mutex<NativeDragState> = Mutex::new(NativeDragState::Idle);

pub fn request_drag(hwnd: HWND, request: DragRequest) -> AppResult<()> {
    let mut state = DRAG_STATE
        .lock()
        .map_err(|_| AppError::DragStateUnavailable)?;

    if !matches!(&*state, NativeDragState::Idle) {
        return Err(AppError::DragBusy);
    }

    *state = NativeDragState::Pending(request);

    let result = unsafe { PostMessageW(Some(hwnd), WM_NATIVE_DRAG, WPARAM(0), LPARAM(0)) };

    if let Err(error) = result {
        *state = NativeDragState::Idle;

        return Err(error.into());
    }

    tracing::debug!("Native drag request queued");

    Ok(())
}

fn take_pending_drag() -> AppResult<Option<DragRequest>> {
    let mut state = DRAG_STATE
        .lock()
        .map_err(|_| AppError::DragStateUnavailable)?;

    if !matches!(&*state, NativeDragState::Pending(_)) {
        return Ok(None);
    }

    match std::mem::replace(&mut *state, NativeDragState::Executing) {
        NativeDragState::Pending(request) => Ok(Some(request)),

        previous => {
            *state = previous;

            Ok(None)
        }
    }
}

struct DragExecutionGuard;

impl Drop for DragExecutionGuard {
    fn drop(&mut self) {
        match DRAG_STATE.lock() {
            Ok(mut state) => {
                *state = NativeDragState::Idle;
            }

            Err(_) => {
                tracing::error!(code = "E_DRAG_STATE", "Failed to reset native drag state");
            }
        }
    }
}

fn execute_drag() -> AppResult<()> {
    let Some(request) = take_pending_drag()? else {
        return Ok(());
    };

    let _guard = DragExecutionGuard;

    tracing::debug!("Executing native drag request");

    match request {
        DragRequest::Files(paths, mode) => {
            drag_files(&paths, mode)?;
        }

        DragRequest::Text(text, mode) => {
            drag_text(&text, mode)?;
        }
    }

    tracing::debug!("Native drag operation finished");

    Ok(())
}

pub fn execute_pending_drag() {
    if let Err(error) = execute_drag() {
        if error.is_cancelled() {
            tracing::debug!("Native drag cancelled");
            return;
        }

        events::emit_error("drag.execute", "Native drag failed", error);
    }
}
