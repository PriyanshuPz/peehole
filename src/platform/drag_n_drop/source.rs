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

use windows_core::{BOOL, HRESULT, Result, implement};

use super::{
    data::{create_file_data_object, create_text_data_object},
    ole::OleGuard,
};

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

fn start_drag(data: &IDataObject, mode: DragMode) -> Result<()> {
    let source: IDropSource = NativeDropSource::new(mode).into();

    let mut effect = DROPEFFECT_NONE;

    unsafe {
        DoDragDrop(data, &source, DROPEFFECT_COPY, &mut effect).ok()?;
    }

    Ok(())
}

pub fn drag_text(text: &str, mode: DragMode) -> Result<()> {
    if text.is_empty() {
        return Ok(());
    }

    let _ole = OleGuard::new()?;
    let data = create_text_data_object(text)?;

    start_drag(&data, mode)
}

pub fn drag_files(paths: &[PathBuf], mode: DragMode) -> Result<()> {
    let Some(path) = paths.first() else {
        return Ok(());
    };

    let _ole = OleGuard::new()?;
    let data = create_file_data_object(path)?;

    start_drag(&data, mode)
}
