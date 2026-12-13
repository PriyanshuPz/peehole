use std::{os::windows::ffi::OsStrExt, path::PathBuf};
use windows::Win32::{
    Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, S_OK},
    System::{
        Com::{CoTaskMemFree, IDataObject},
        Ole::{
            DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, DoDragDrop, IDropSource,
            IDropSource_Impl, OleInitialize, OleUninitialize,
        },
        SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
    },
    UI::Shell::Common::ITEMIDLIST,
};
use windows_core::{BOOL, HRESULT, PCWSTR, Result, implement};

use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName};

struct Pidl(*mut ITEMIDLIST);

impl Drop for Pidl {
    fn drop(&mut self) {
        unsafe {
            CoTaskMemFree(Some(self.0.cast()));
        }
    }
}

#[implement(IDropSource)]
struct FileDropSource;

#[allow(non_snake_case)]
impl IDropSource_Impl for FileDropSource_Impl {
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
struct OleGuard;

impl OleGuard {
    fn new() -> Result<Self> {
        unsafe {
            OleInitialize(None)?;
        }

        Ok(Self)
    }
}

impl Drop for OleGuard {
    fn drop(&mut self) {
        unsafe {
            OleUninitialize();
        }
    }
}

pub fn drag_files(paths: &[PathBuf]) -> Result<()> {
    let Some(path) = paths.first() else {
        return Ok(());
    };

    let _ole = OleGuard::new()?;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let shell_item: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)? };

    let data_object: IDataObject = unsafe { shell_item.BindToHandler(None, &BHID_DataObject)? };

    let drop_source: IDropSource = FileDropSource.into();

    let mut effect = DROPEFFECT_NONE;

    println!("Dragging: {}", path.display());

    let result = unsafe { DoDragDrop(&data_object, &drop_source, DROPEFFECT_COPY, &mut effect) };

    println!("Drag result: {:?}", result);
    println!("Drop effect: {:?}", effect);

    result.ok()?;

    Ok(())
}
