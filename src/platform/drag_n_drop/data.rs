use std::{
    ffi::{OsString, c_void},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
    ptr::{copy_nonoverlapping, null_mut},
    slice,
};

use windows::Win32::{
    Foundation::{GlobalFree, HGLOBAL, POINT, S_OK, SetLastError, WIN32_ERROR},
    System::{
        Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, TYMED_HGLOBAL},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        Ole::{CF_HDROP, CF_UNICODETEXT, ReleaseStgMedium},
    },
    UI::Shell::{DROPFILES, DragQueryFileW, HDROP, SHCreateDataObject},
};

use windows_core::{BOOL, Error};

use crate::error::{AppError, AppResult};

use super::DropContent;

const MAX_NATIVE_DATA_SIZE: usize = 64 * 1024 * 1024;
const MAX_DROP_FILES: usize = 10_000;

// Native memory ownership

struct GlobalMemory(Option<HGLOBAL>);

impl GlobalMemory {
    fn new(size: usize) -> AppResult<Self> {
        if size == 0 || size > MAX_NATIVE_DATA_SIZE {
            return Err(AppError::NativeDataTooLarge);
        }

        let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, size)? };

        Ok(Self(Some(memory)))
    }

    fn handle(&self) -> HGLOBAL {
        // The handle remains valid until ownership is transferred.
        self.0.unwrap_or_default()
    }

    fn transfer(mut self) {
        self.0.take();
    }
}

impl Drop for GlobalMemory {
    fn drop(&mut self) {
        if let Some(memory) = self.0.take() {
            unsafe {
                if let Err(error) = GlobalFree(Some(memory)) {
                    tracing::warn!(
                        hresult = error.code().0,
                        "Failed to release native global memory"
                    );
                }
            }
        }
    }
}

// Native memory locking

struct GlobalMemoryLock {
    memory: HGLOBAL,
    ptr: *mut c_void,
}

impl GlobalMemoryLock {
    fn new(memory: HGLOBAL) -> AppResult<Self> {
        let ptr = unsafe { GlobalLock(memory) };

        if ptr.is_null() {
            return Err(Error::from_thread().into());
        }

        Ok(Self { memory, ptr })
    }

    fn as_ptr<T>(&self) -> *const T {
        self.ptr.cast()
    }

    fn as_mut_ptr<T>(&mut self) -> *mut T {
        self.ptr.cast()
    }
}

impl Drop for GlobalMemoryLock {
    fn drop(&mut self) {
        unsafe {
            SetLastError(WIN32_ERROR(0));

            if let Err(error) = GlobalUnlock(self.memory) {
                // GlobalUnlock can return FALSE with NO_ERROR
                // when the lock count reaches zero.
                if error.code().0 != 0 {
                    tracing::warn!(
                        hresult = error.code().0,
                        "Failed to unlock native global memory"
                    );
                }
            }
        }
    }
}

// COM storage medium ownership

struct StorageMedium(STGMEDIUM);

impl StorageMedium {
    fn new(data: &IDataObject, format: &FORMATETC) -> AppResult<Self> {
        let medium = unsafe { data.GetData(format)? };

        Ok(Self(medium))
    }

    fn global_memory(&self) -> AppResult<HGLOBAL> {
        if self.0.tymed != TYMED_HGLOBAL.0 as u32 {
            return Err(AppError::InvalidDataMedium);
        }

        let memory = unsafe { self.0.u.hGlobal };

        if memory.0.is_null() {
            return Err(AppError::InvalidDataMedium);
        }

        Ok(memory)
    }
}

impl Drop for StorageMedium {
    fn drop(&mut self) {
        unsafe {
            ReleaseStgMedium(&mut self.0);
        }
    }
}

// Clipboard formats

fn text_format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_UNICODETEXT.0,
        ptd: null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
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

// Data object creation

fn create_data_object(format: &FORMATETC, memory: GlobalMemory) -> AppResult<IDataObject> {
    unsafe {
        let data_object: IDataObject = SHCreateDataObject(None, None, None)?;

        let mut medium = STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            ..Default::default()
        };

        medium.u.hGlobal = memory.handle();

        data_object.SetData(format, &medium, true)?;

        // IDataObject owns the memory after SetData succeeds.
        memory.transfer();

        Ok(data_object)
    }
}

// Text creation

pub(super) fn create_text_data_object(text: &str) -> AppResult<IDataObject> {
    if text.contains('\0') {
        return Err(AppError::InvalidNativeString);
    }

    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();

    let size = wide
        .len()
        .checked_mul(size_of::<u16>())
        .ok_or(AppError::NativeDataTooLarge)?;

    let memory = GlobalMemory::new(size)?;

    {
        let mut lock = GlobalMemoryLock::new(memory.handle())?;

        unsafe {
            copy_nonoverlapping(wide.as_ptr(), lock.as_mut_ptr::<u16>(), wide.len());
        }
    }

    create_data_object(&text_format(), memory)
}

// File creation

pub(super) fn create_file_data_object(paths: &[PathBuf]) -> AppResult<IDataObject> {
    if paths.is_empty() {
        return Err(AppError::NoDraggableFiles);
    }

    if paths.len() > MAX_DROP_FILES {
        return Err(AppError::NativeDataTooLarge);
    }

    let mut wide = Vec::<u16>::new();

    for path in paths {
        let encoded: Vec<u16> = path.as_os_str().encode_wide().collect();

        if encoded.is_empty() || encoded.contains(&0) {
            return Err(AppError::InvalidNativeString);
        }

        wide.extend(encoded);
        wide.push(0);
    }

    // CF_HDROP requires a double-null-terminated path list.
    wide.push(0);

    let header_size = size_of::<DROPFILES>();

    let paths_size = wide
        .len()
        .checked_mul(size_of::<u16>())
        .ok_or(AppError::NativeDataTooLarge)?;

    let total_size = header_size
        .checked_add(paths_size)
        .ok_or(AppError::NativeDataTooLarge)?;

    let memory = GlobalMemory::new(total_size)?;

    {
        let mut lock = GlobalMemoryLock::new(memory.handle())?;

        let header = DROPFILES {
            pFiles: header_size as u32,
            pt: POINT::default(),
            fNC: BOOL(0),
            fWide: BOOL(1),
        };

        unsafe {
            let ptr = lock.as_mut_ptr::<u8>();

            ptr.cast::<DROPFILES>().write(header);

            copy_nonoverlapping(
                wide.as_ptr(),
                ptr.add(header_size).cast::<u16>(),
                wide.len(),
            );
        }
    }

    create_data_object(&file_format(), memory)
}

// Format detection

pub(super) fn has_text(data: &IDataObject) -> bool {
    unsafe { data.QueryGetData(&text_format()) == S_OK }
}

pub(super) fn has_files(data: &IDataObject) -> bool {
    unsafe { data.QueryGetData(&file_format()) == S_OK }
}

pub(super) fn has_content(data: &IDataObject) -> bool {
    has_files(data) || has_text(data)
}

// Text extraction

pub(super) fn extract_text(data: &IDataObject) -> AppResult<String> {
    let medium = StorageMedium::new(data, &text_format())?;

    let memory = medium.global_memory()?;

    let size = unsafe { GlobalSize(memory) };

    if size < size_of::<u16>() {
        return Err(AppError::InvalidDropData);
    }

    if size > MAX_NATIVE_DATA_SIZE {
        return Err(AppError::NativeDataTooLarge);
    }

    let lock = GlobalMemoryLock::new(memory)?;

    let buffer = unsafe { slice::from_raw_parts(lock.as_ptr::<u16>(), size / size_of::<u16>()) };

    let length = buffer
        .iter()
        .position(|&ch| ch == 0)
        .ok_or(AppError::InvalidDropData)?;

    Ok(String::from_utf16_lossy(&buffer[..length]))
}

// File extraction

pub(super) fn extract_files(data: &IDataObject) -> AppResult<Vec<PathBuf>> {
    let medium = StorageMedium::new(data, &file_format())?;

    let memory = medium.global_memory()?;

    let size = unsafe { GlobalSize(memory) };

    if size < size_of::<DROPFILES>() {
        return Err(AppError::InvalidDropData);
    }

    if size > MAX_NATIVE_DATA_SIZE {
        return Err(AppError::NativeDataTooLarge);
    }

    let drop = HDROP(memory.0);

    let count = unsafe { DragQueryFileW(drop, u32::MAX, None) } as usize;

    if count == 0 {
        return Err(AppError::InvalidDropData);
    }

    if count > MAX_DROP_FILES {
        return Err(AppError::NativeDataTooLarge);
    }

    let mut paths = Vec::with_capacity(count);

    for index in 0..count {
        let length = unsafe { DragQueryFileW(drop, index as u32, None) } as usize;

        if length == 0 {
            return Err(AppError::InvalidDropData);
        }

        if length > 32_767 {
            return Err(AppError::NativeDataTooLarge);
        }

        let mut buffer = vec![0u16; length + 1];

        let copied = unsafe { DragQueryFileW(drop, index as u32, Some(&mut buffer)) } as usize;

        if copied != length || copied >= buffer.len() {
            return Err(AppError::InvalidDropData);
        }

        let path = OsString::from_wide(&buffer[..copied]);

        paths.push(PathBuf::from(path));
    }

    Ok(paths)
}

// Content extraction

pub(super) fn extract_content(data: &IDataObject) -> AppResult<Option<DropContent>> {
    if has_files(data) {
        let files = extract_files(data)?;

        return Ok(Some(DropContent::Files(files)));
    }

    if has_text(data) {
        let text = extract_text(data)?;

        if text.is_empty() {
            return Ok(None);
        }

        return Ok(Some(DropContent::Text(text)));
    }

    Ok(None)
}
