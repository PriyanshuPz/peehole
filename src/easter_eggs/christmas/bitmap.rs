use std::{ffi::c_void, ptr};

use image::imageops::FilterType;

use windows::Win32::{
    Foundation::{COLORREF, HWND, POINT, SIZE},
    Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
        HGDIOBJ, SelectObject,
    },
    UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow},
};

use crate::error::{AppError, AppResult};

use super::hat::HatBounds;

const HAT_IMAGE: &[u8] = include_bytes!("../../../assets/images/santa-hat.png");

struct MemoryDc(HDC);

impl MemoryDc {
    fn new() -> AppResult<Self> {
        let dc = unsafe { CreateCompatibleDC(None) };

        if dc.0.is_null() {
            return Err(AppError::SeasonalDeviceContext);
        }

        Ok(Self(dc))
    }
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        unsafe {
            if !DeleteDC(self.0).as_bool() {
                tracing::warn!("Failed to release seasonal device context");
            }
        }
    }
}

struct Bitmap(HBITMAP);

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            if !DeleteObject(HGDIOBJ(self.0.0)).as_bool() {
                tracing::warn!("Failed to release seasonal bitmap");
            }
        }
    }
}

struct SelectedBitmap {
    dc: HDC,
    previous: HGDIOBJ,
}

impl Drop for SelectedBitmap {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.dc, self.previous);
        }
    }
}

fn premultiply(channel: u8, alpha: u8) -> u8 {
    ((channel as u16 * alpha as u16 + 127) / 255) as u8
}

fn load_pixels(width: u32, height: u32) -> AppResult<Vec<u8>> {
    let image = image::load_from_memory(HAT_IMAGE)
        .map_err(AppError::SeasonalImage)?
        .resize_exact(width, height, FilterType::Lanczos3)
        .into_rgba8();

    let mut pixels = image.into_raw();

    // Win32 layered windows require premultiplied BGRA.
    for pixel in pixels.chunks_exact_mut(4) {
        let red = pixel[0];
        let green = pixel[1];
        let blue = pixel[2];
        let alpha = pixel[3];

        pixel[0] = premultiply(blue, alpha);
        pixel[1] = premultiply(green, alpha);
        pixel[2] = premultiply(red, alpha);
    }

    Ok(pixels)
}

pub fn render_hat(hwnd: HWND, bounds: HatBounds) -> AppResult<()> {
    if !(1..=1024).contains(&bounds.width) || !(1..=1024).contains(&bounds.height) {
        return Err(AppError::SeasonalBitmap);
    }

    let pixels = load_pixels(bounds.width as u32, bounds.height as u32)?;

    let dc = MemoryDc::new()?;

    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bounds.width,
            biHeight: -bounds.height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits: *mut c_void = ptr::null_mut();

    let bitmap =
        Bitmap(unsafe { CreateDIBSection(Some(dc.0), &info, DIB_RGB_COLORS, &mut bits, None, 0)? });

    if bits.is_null() || bitmap.0.0.is_null() {
        return Err(AppError::SeasonalBitmap);
    }

    unsafe {
        ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast::<u8>(), pixels.len());
    }

    let previous = unsafe { SelectObject(dc.0, HGDIOBJ(bitmap.0.0)) };

    if previous.0.is_null() || previous.0 as isize == -1 {
        return Err(AppError::SeasonalBitmap);
    }

    let _selection = SelectedBitmap { dc: dc.0, previous };

    let destination = POINT {
        x: bounds.x,
        y: bounds.y,
    };

    let source = POINT { x: 0, y: 0 };

    let size = SIZE {
        cx: bounds.width,
        cy: bounds.height,
    };

    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };

    unsafe {
        UpdateLayeredWindow(
            hwnd,
            None,
            Some(&destination),
            Some(&size),
            Some(dc.0),
            Some(&source),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_channel() {
        assert_eq!(premultiply(255, 0), 0);
    }

    #[test]
    fn opaque_channel() {
        assert_eq!(premultiply(128, 255), 128);
    }

    #[test]
    fn partially_transparent_channel() {
        assert_eq!(premultiply(255, 128), 128);
        assert_eq!(premultiply(100, 128), 50);
    }

    #[test]
    fn image_dimensions() {
        let pixels = load_pixels(96, 90).unwrap();

        assert_eq!(pixels.len(), 96 * 90 * 4);
    }
}
