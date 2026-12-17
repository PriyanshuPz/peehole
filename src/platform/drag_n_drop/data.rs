use std::{
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{copy_nonoverlapping, null_mut},
    slice,
};

use windows::Win32::{
    Foundation::{GlobalFree, S_OK},
    System::{
        Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, TYMED_HGLOBAL},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        Ole::{CF_UNICODETEXT, ReleaseStgMedium},
    },
    UI::Shell::{BHID_DataObject, IShellItem, SHCreateDataObject, SHCreateItemFromParsingName},
};

use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};

use windows::Win32::{
    System::Ole::CF_HDROP,
    UI::Shell::{DragQueryFileW, HDROP},
};

use windows_core::{Error, PCWSTR, Result};

fn text_format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_UNICODETEXT.0,
        ptd: null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

pub(super) fn create_text_data_object(text: &str) -> Result<IDataObject> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let data_object: IDataObject = SHCreateDataObject(None, None, None)?;

        let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * size_of::<u16>())?;

        let ptr = GlobalLock(memory) as *mut u16;

        if ptr.is_null() {
            let error = Error::from_thread();
            let _ = GlobalFree(Some(memory));

            return Err(error);
        }

        copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());

        let _ = GlobalUnlock(memory);

        let mut medium = STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            ..Default::default()
        };

        medium.u.hGlobal = memory;

        if let Err(error) = data_object.SetData(&text_format(), &medium, true) {
            let _ = GlobalFree(Some(memory));

            return Err(error);
        }

        Ok(data_object)
    }
}

pub(super) fn create_file_data_object(path: &Path) -> Result<IDataObject> {
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let shell_item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)?;

        shell_item.BindToHandler(None, &BHID_DataObject)
    }
}

pub(super) fn extract_text(data: &IDataObject) -> Option<String> {
    unsafe {
        let mut medium = data.GetData(&text_format()).ok()?;

        let result = read_text_medium(&medium);

        ReleaseStgMedium(&mut medium);

        result
    }
}

fn read_text_medium(medium: &STGMEDIUM) -> Option<String> {
    if medium.tymed != TYMED_HGLOBAL.0 as u32 {
        return None;
    }

    unsafe {
        let memory = medium.u.hGlobal;
        let size = GlobalSize(memory);

        if size < size_of::<u16>() {
            return None;
        }

        let ptr = GlobalLock(memory) as *const u16;

        if ptr.is_null() {
            return None;
        }

        let buffer = slice::from_raw_parts(ptr, size / size_of::<u16>());

        let length = buffer
            .iter()
            .position(|&ch| ch == 0)
            .unwrap_or(buffer.len());

        let text = String::from_utf16_lossy(&buffer[..length]);

        let _ = GlobalUnlock(memory);

        Some(text)
    }
}

fn file_format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

pub(super) fn has_text(data: &IDataObject) -> bool {
    unsafe { data.QueryGetData(&text_format()) == S_OK }
}

pub(super) fn has_files(data: &IDataObject) -> bool {
    unsafe { data.QueryGetData(&file_format()) == S_OK }
}

pub(super) fn extract_files(data: &IDataObject) -> Option<Vec<PathBuf>> {
    unsafe {
        let mut medium = data.GetData(&file_format()).ok()?;

        let result = read_file_medium(&medium);

        ReleaseStgMedium(&mut medium);

        result
    }
}

fn read_file_medium(medium: &STGMEDIUM) -> Option<Vec<PathBuf>> {
    if medium.tymed != TYMED_HGLOBAL.0 as u32 {
        return None;
    }

    unsafe {
        let drop = HDROP(medium.u.hGlobal.0);

        let count = DragQueryFileW(drop, u32::MAX, None);

        let mut paths = Vec::with_capacity(count as usize);

        for index in 0..count {
            let length = DragQueryFileW(drop, index, None);

            if length == 0 {
                continue;
            }

            let mut buffer = vec![0u16; length as usize + 1];

            let copied = DragQueryFileW(drop, index, Some(&mut buffer));

            if copied == 0 {
                continue;
            }

            let path = OsString::from_wide(&buffer[..copied as usize]);

            paths.push(PathBuf::from(path));
        }

        if paths.is_empty() { None } else { Some(paths) }
    }
}

use super::DropContent;

pub(super) fn has_content(data: &IDataObject) -> bool {
    has_files(data) || has_text(data)
}

pub(super) fn extract_content(data: &IDataObject) -> Option<DropContent> {
    if let Some(files) = extract_files(data) {
        return Some(DropContent::Files(files));
    }

    if let Some(text) = extract_text(data) {
        if !text.is_empty() {
            return Some(DropContent::Text(text));
        }
    }

    None
}
