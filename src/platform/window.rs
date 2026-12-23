use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use windows::Win32::Foundation::{
    GetLastError, HWND, LPARAM, RECT, SetLastError, WIN32_ERROR, WPARAM,
};

use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;

use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, GetWindowRect, HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST,
    IsIconic, IsWindowVisible, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageW,
    SetWindowPos, ShowWindow, WM_NCLBUTTONDOWN, WS_EX_TOPMOST,
};

use crate::{
    error::{AppError, AppResult},
    platform::{
        drag_n_drop::{DropContent, DropRegistration},
        positioning::{move_window_to_cursor, resize_window_compact},
        tray::restore_window,
    },
};

pub fn get_hwnd(window: &Window) -> AppResult<HWND> {
    let handle =
        HasWindowHandle::window_handle(window).map_err(|_| AppError::WindowHandleUnavailable)?;

    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return Err(AppError::UnsupportedWindowHandle);
    };

    Ok(HWND(win32.hwnd.get() as *mut core::ffi::c_void))
}

pub fn start_window_drag(window: &Window) -> AppResult<()> {
    let hwnd = get_hwnd(window)?;

    unsafe {
        // There may not be an active mouse capture.
        let _ = ReleaseCapture();

        let _ = SendMessageW(
            hwnd,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(0)),
        );
    }

    Ok(())
}

fn get_extended_style(hwnd: HWND) -> AppResult<u32> {
    unsafe {
        SetLastError(WIN32_ERROR(0));

        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);

        if style == 0 {
            let error = GetLastError();

            if error.0 != 0 {
                return Err(windows::core::Error::from_hresult(
                    windows::core::HRESULT::from_thread(),
                )
                .into());
            }
        }

        Ok(style as u32)
    }
}

pub(crate) fn is_hwnd_pinned(hwnd: HWND) -> AppResult<bool> {
    let style = get_extended_style(hwnd)?;

    Ok((style & WS_EX_TOPMOST.0) != 0)
}

pub fn is_window_pinned(window: &Window) -> AppResult<bool> {
    is_hwnd_pinned(get_hwnd(window)?)
}

fn set_hwnd_pin(hwnd: HWND, pinned: bool) -> AppResult<()> {
    unsafe {
        SetWindowPos(
            hwnd,
            Some(if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )?;
    }

    Ok(())
}

pub fn set_window_pin(window: &Window, pinned: bool) -> AppResult<()> {
    set_hwnd_pin(get_hwnd(window)?, pinned)
}

pub fn toggle_window_pin(window: &Window) -> AppResult<bool> {
    let hwnd = get_hwnd(window)?;

    let pinned = !is_hwnd_pinned(hwnd)?;

    set_hwnd_pin(hwnd, pinned)?;

    is_hwnd_pinned(hwnd)
}

pub fn hide_window(window: &Window) -> AppResult<()> {
    let hwnd = get_hwnd(window)?;

    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }

    tracing::debug!("Window hidden");

    Ok(())
}

pub fn toggle_visibility(
    hwnd: HWND,
    spawn_near_cursor: bool,
    spawn_compact: bool,
) -> AppResult<bool> {
    unsafe {
        if IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_HIDE);

            tracing::debug!("Window hidden");

            return Ok(false);
        }
    }

    let pinned = is_hwnd_pinned(hwnd)?;

    if spawn_compact {
        if let Err(error) = resize_window_compact(hwnd) {
            tracing::warn!(
                operation = "window.resize.compact",
                error = %error,
                "Failed to resize window"
            );
        }
    }

    if spawn_near_cursor {
        if let Err(error) = move_window_to_cursor(hwnd) {
            tracing::warn!(
                operation = "window.position.cursor",
                error = %error,
                "Failed to position window"
            );
        }
    }

    restore_window(hwnd);

    set_hwnd_pin(hwnd, pinned)?;

    tracing::debug!(pinned, spawn_near_cursor, spawn_compact, "Window restored");

    Ok(true)
}

pub fn register_drop_target(
    window: &Window,
    on_drop: impl Fn(DropContent) + Send + Sync + 'static,
) -> AppResult<DropRegistration> {
    let hwnd = get_hwnd(window)?;

    Ok(DropRegistration::new(hwnd, on_drop)?)
}

pub fn window_rect(hwnd: HWND) -> AppResult<RECT> {
    let mut rect = RECT::default();

    unsafe {
        GetWindowRect(hwnd, &mut rect)?;
    }

    Ok(rect)
}

pub fn window_scale_factor(hwnd: HWND) -> f32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };

    if dpi == 0 {
        tracing::debug!("Window DPI unavailable, using default scale factor");

        return 1.0;
    }

    dpi as f32 / 96.0
}

pub fn is_window_visible(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() }
}
