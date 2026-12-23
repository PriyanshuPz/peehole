use std::{
    ffi::c_void, marker::PhantomData, mem::size_of, os::windows::ffi::OsStrExt, path::Path, rc::Rc,
    sync::Arc,
};

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{
            BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS,
            DeleteDC, DeleteObject, GetDIBits, GetObjectW, HBITMAP, HDC, HGDIOBJ,
        },
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY},
    },
    core::PCWSTR,
};

use crate::error::{AppError, AppResult};

const MAX_THUMBNAIL_SIZE: i32 = 4096;
const MAX_BITMAP_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

// COM lifetime management.

struct ComGuard {
    _thread_bound: PhantomData<Rc<()>>,
}

impl ComGuard {
    fn new() -> AppResult<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }

        Ok(Self {
            _thread_bound: PhantomData,
        })
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

// Bitmap lifetime management.

struct BitmapGuard(HBITMAP);

impl BitmapGuard {
    fn new(bitmap: HBITMAP) -> AppResult<Self> {
        if bitmap.0.is_null() {
            return Err(AppError::InvalidThumbnailBitmap);
        }

        Ok(Self(bitmap))
    }
}

impl Drop for BitmapGuard {
    fn drop(&mut self) {
        let deleted = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };

        if !deleted.as_bool() {
            tracing::warn!("Failed to release thumbnail bitmap");
        }
    }
}

// Device context lifetime management.

struct DeviceContextGuard(HDC);

impl DeviceContextGuard {
    fn new() -> AppResult<Self> {
        let dc = unsafe { CreateCompatibleDC(None) };

        if dc.0.is_null() {
            return Err(AppError::DeviceContextCreation);
        }

        Ok(Self(dc))
    }
}

impl Drop for DeviceContextGuard {
    fn drop(&mut self) {
        let deleted = unsafe { DeleteDC(self.0) };

        if !deleted.as_bool() {
            tracing::warn!("Failed to release thumbnail device context");
        }
    }
}

// Thumbnail extraction.

pub fn get_thumbnail(path: &Path, size: i32) -> AppResult<Option<Thumbnail>> {
    if size <= 0 || size > MAX_THUMBNAIL_SIZE {
        return Err(AppError::InvalidThumbnailSize);
    }

    if !path.try_exists()? {
        return Err(AppError::FileMissing);
    }

    let path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let _com = ComGuard::new()?;

    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None)? };

    let bitmap =
        match unsafe { factory.GetImage(SIZE { cx: size, cy: size }, SIIGBF_THUMBNAILONLY) } {
            Ok(bitmap) => bitmap,

            Err(error) => {
                tracing::trace!(hresult = error.code().0, "Shell thumbnail unavailable");

                return Ok(None);
            }
        };

    let bitmap = BitmapGuard::new(bitmap)?;

    let thumbnail = bitmap_to_thumbnail(bitmap.0)?;

    Ok(Some(thumbnail))
}

fn bitmap_to_thumbnail(bitmap: HBITMAP) -> AppResult<Thumbnail> {
    let mut info = BITMAP::default();

    let result = unsafe {
        GetObjectW(
            HGDIOBJ(bitmap.0),
            size_of::<BITMAP>() as i32,
            Some(&mut info as *mut BITMAP as *mut c_void),
        )
    };

    if result != size_of::<BITMAP>() as i32 {
        return Err(AppError::BitmapMetadata);
    }

    let width = info.bmWidth;

    let height = info
        .bmHeight
        .checked_abs()
        .ok_or(AppError::InvalidThumbnailBitmap)?;

    if width <= 0 || height <= 0 {
        return Err(AppError::InvalidThumbnailBitmap);
    }

    let len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|len| len.checked_mul(4))
        .ok_or(AppError::ThumbnailTooLarge)?;

    if len > MAX_BITMAP_BYTES {
        return Err(AppError::ThumbnailTooLarge);
    }

    let mut pixels = vec![0u8; len];

    let mut bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let dc = DeviceContextGuard::new()?;

    let result = unsafe {
        GetDIBits(
            dc.0,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut c_void),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        )
    };

    if result != height {
        return Err(AppError::BitmapRead);
    }

    // Some Shell bitmaps do not contain alpha.
    if pixels.chunks_exact(4).all(|pixel| pixel[3] == 0) {
        for pixel in pixels.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
    }

    Ok(Thumbnail {
        width: width as u32,
        height: height as u32,
        pixels,
    })
}

pub fn load_thumbnail(path: &Path, size: i32) -> AppResult<Option<Arc<RenderImage>>> {
    let Some(thumbnail) = get_thumbnail(path, size)? else {
        return Ok(None);
    };

    let buffer = RgbaImage::from_raw(thumbnail.width, thumbnail.height, thumbnail.pixels)
        .ok_or(AppError::InvalidThumbnailBuffer)?;

    let frame = Frame::new(buffer);

    Ok(Some(Arc::new(RenderImage::new([frame]))))
}
