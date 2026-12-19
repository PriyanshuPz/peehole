use std::{ffi::c_void, mem::size_of, os::windows::ffi::OsStrExt, path::Path};

use gpui::RenderImage;
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::{
            BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS,
            DeleteDC, DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
        },
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY},
    },
    core::PCWSTR,
};

use image::{Frame, RgbaImage};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

struct ComGuard;

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

struct BitmapGuard(HBITMAP);

impl Drop for BitmapGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(self.0.0));
        }
    }
}

pub fn get_thumbnail(path: &Path, size: i32) -> Option<Thumbnail> {
    if size <= 0 {
        return None;
    }

    let path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;

        let _com = ComGuard;

        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;

        let bitmap = factory
            .GetImage(SIZE { cx: size, cy: size }, SIIGBF_THUMBNAILONLY)
            .ok()?;

        let bitmap = BitmapGuard(bitmap);

        bitmap_to_thumbnail(bitmap.0)
    }
}

unsafe fn bitmap_to_thumbnail(bitmap: HBITMAP) -> Option<Thumbnail> {
    unsafe {
        let mut info = BITMAP::default();

        let result = GetObjectW(
            HGDIOBJ(bitmap.0),
            size_of::<BITMAP>() as i32,
            Some(&mut info as *mut BITMAP as *mut c_void),
        );

        if result == 0 {
            return None;
        }

        let width = info.bmWidth;
        let height = info.bmHeight.checked_abs()?;

        if width <= 0 || height <= 0 {
            return None;
        }

        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;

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

        let dc = CreateCompatibleDC(None);

        if dc.0.is_null() {
            return None;
        }

        let result = GetDIBits(
            dc,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr() as *mut c_void),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        );

        let _ = DeleteDC(dc);

        if result != height {
            return None;
        }

        // Some Shell bitmaps do not contain alpha.
        if pixels.chunks_exact(4).all(|p| p[3] == 0) {
            for pixel in pixels.chunks_exact_mut(4) {
                pixel[3] = 255;
            }
        }

        Some(Thumbnail {
            width: width as u32,
            height: height as u32,
            pixels,
        })
    }
}

pub fn load_thumbnail(path: &Path, size: i32) -> Option<Arc<RenderImage>> {
    let thumbnail = get_thumbnail(path, size)?;

    let buffer = RgbaImage::from_raw(thumbnail.width, thumbnail.height, thumbnail.pixels)?;

    let frame = Frame::new(buffer);

    Some(Arc::new(RenderImage::new([frame])))
}
