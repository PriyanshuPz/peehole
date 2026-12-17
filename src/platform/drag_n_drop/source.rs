use std::path::PathBuf;

use windows::Win32::{
    Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, S_OK},
    System::{
        Com::IDataObject,
        Ole::{
            DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, DoDragDrop, IDropSource, IDropSource_Impl,
        },
        SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
    },
};

use windows_core::{BOOL, HRESULT, Result, implement};

use super::{
    data::{create_file_data_object, create_text_data_object},
    ole::OleGuard,
};

#[implement(IDropSource)]
struct NativeDropSource;

#[allow(non_snake_case)]
impl IDropSource_Impl for NativeDropSource_Impl {
    fn QueryContinueDrag(&self, escape_pressed: BOOL, key_state: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape_pressed.as_bool() {
            return DRAGDROP_S_CANCEL;
        }

        if !key_state.contains(MK_LBUTTON) {
            return DRAGDROP_S_DROP;
        }

        S_OK
    }

    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

fn start_drag(data: &IDataObject) -> Result<()> {
    let source: IDropSource = NativeDropSource.into();
    let mut effect = DROPEFFECT_NONE;

    unsafe {
        DoDragDrop(data, &source, DROPEFFECT_COPY, &mut effect).ok()?;
    }

    Ok(())
}

pub fn drag_text(text: &str) -> Result<()> {
    if text.is_empty() {
        return Ok(());
    }

    let _ole = OleGuard::new()?;
    let data = create_text_data_object(text)?;

    start_drag(&data)
}

pub fn drag_files(paths: &[PathBuf]) -> Result<()> {
    let Some(path) = paths.first() else {
        return Ok(());
    };

    let _ole = OleGuard::new()?;
    let data = create_file_data_object(path)?;

    start_drag(&data)
}
