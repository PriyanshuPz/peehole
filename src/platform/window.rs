use std::path::PathBuf;

use gpui::{Result, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SendMessageW, SetWindowPos, WM_NCLBUTTONDOWN, WS_EX_TOPMOST,
};

pub fn start_window_drag(window: &Window) {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };

    let raw_handle = handle.as_raw();

    let raw_window_handle::RawWindowHandle::Win32(win32) = raw_handle else {
        return;
    };

    let hwnd = HWND(win32.hwnd.get() as *mut core::ffi::c_void);

    unsafe {
        let _ = ReleaseCapture();

        let _ = SendMessageW(
            hwnd,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(0)),
        );
    }
}

pub fn toggle_window_pin(window: &Window) -> Option<bool> {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return None;
    };

    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };

    let hwnd = HWND(win32.hwnd.get() as *mut core::ffi::c_void);

    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);

        let is_pinned = (style as u32 & WS_EX_TOPMOST.0) != 0;

        let _ = SetWindowPos(
            hwnd,
            Some(if is_pinned {
                HWND_NOTOPMOST
            } else {
                HWND_TOPMOST
            }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
        .ok()?;

        Some(!is_pinned)
    }
}
