use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

use windows::Win32::{
    Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, S_OK},
    System::{
        Com::IDataObject,
        Ole::{
            DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, DoDragDrop, IDropSource, IDropSource_Impl,
        },
        SystemServices::{MK_LBUTTON, MK_RBUTTON, MODIFIERKEYS_FLAGS},
    },
};

use windows_core::{BOOL, HRESULT, implement};

use super::{
    data::{create_file_data_object, create_text_data_object},
    ole::OleGuard,
};
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragMode {
    Mouse,
    Keyboard,
}

#[implement(IDropSource)]
struct NativeDropSource {
    mode: DragMode,
    pressed: AtomicBool,
}

impl NativeDropSource {
    fn new(mode: DragMode) -> Self {
        Self {
            mode,
            pressed: AtomicBool::new(false),
        }
    }
}

#[allow(non_snake_case)]
impl IDropSource_Impl for NativeDropSource_Impl {
    fn QueryContinueDrag(&self, escape_pressed: BOOL, key_state: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape_pressed.as_bool() || key_state.contains(MK_RBUTTON) {
            return DRAGDROP_S_CANCEL;
        }

        let left_pressed = key_state.contains(MK_LBUTTON);

        match self.mode {
            DragMode::Mouse => {
                if !left_pressed {
                    return DRAGDROP_S_DROP;
                }
            }

            DragMode::Keyboard => {
                if left_pressed {
                    self.pressed.store(true, Ordering::Relaxed);
                } else if self.pressed.load(Ordering::Relaxed) {
                    return DRAGDROP_S_DROP;
                }
            }
        }

        S_OK
    }

    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

fn start_drag(data: &IDataObject, mode: DragMode) -> AppResult<()> {
    let source: IDropSource = NativeDropSource::new(mode).into();

    let mut effect = DROPEFFECT_NONE;

    let result = unsafe { DoDragDrop(data, &source, DROPEFFECT_COPY, &mut effect) };

    match result {
        DRAGDROP_S_CANCEL => Err(AppError::Cancelled),

        DRAGDROP_S_DROP if effect == DROPEFFECT_NONE => Err(AppError::Cancelled),

        DRAGDROP_S_DROP => {
            tracing::debug!(
                mode = ?mode,
                effect = effect.0,
                "Native drop completed"
            );

            Ok(())
        }

        result => {
            result.ok()?;

            tracing::warn!(hresult = result.0, "Unexpected OLE drag result");

            Err(AppError::UnexpectedDragResult)
        }
    }
}

pub fn drag_text(text: &str, mode: DragMode) -> AppResult<()> {
    if text.is_empty() {
        return Err(AppError::Cancelled);
    }

    let _ole = OleGuard::new()?;
    let data = create_text_data_object(text)?;

    tracing::debug!(
        text_length = text.len(),
        mode = ?mode,
        "Starting native text drag"
    );

    start_drag(&data, mode)
}

pub fn drag_files(paths: &[PathBuf], mode: DragMode) -> AppResult<()> {
    if paths.is_empty() {
        return Err(AppError::NoDraggableFiles);
    }

    let _ole = OleGuard::new()?;
    let data = create_file_data_object(paths)?;

    tracing::debug!(
        file_count = paths.len(),
        mode = ?mode,
        "Starting native file drag"
    );

    start_drag(&data, mode)
}
