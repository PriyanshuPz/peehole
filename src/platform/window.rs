use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};

use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;

use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST, IsIconic,
    IsWindowVisible, SW_HIDE, SW_RESTORE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageW,
    SetForegroundWindow, SetWindowPos, ShowWindow, WM_NCLBUTTONDOWN, WS_EX_TOPMOST,
};

use crate::platform::tray::restore_window;

pub fn get_hwnd(window: &Window) -> Option<HWND> {
    let handle = HasWindowHandle::window_handle(window).ok()?;

    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };

    Some(HWND(win32.hwnd.get() as *mut core::ffi::c_void))
}

pub fn start_window_drag(window: &Window) {
    let Some(hwnd) = get_hwnd(window) else {
        return;
    };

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

pub fn is_window_pinned(window: &Window) -> Option<bool> {
    let hwnd = get_hwnd(window)?;

    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);

        Some((style as u32 & WS_EX_TOPMOST.0) != 0)
    }
}

pub fn set_window_pin(window: &Window, pinned: bool) -> Option<()> {
    let hwnd = get_hwnd(window)?;

    unsafe {
        SetWindowPos(
            hwnd,
            Some(if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
        .ok()?;
    }

    Some(())
}

pub fn toggle_window_pin(window: &Window) -> Option<bool> {
    let pinned = !is_window_pinned(window)?;

    set_window_pin(window, pinned)?;

    Some(pinned)
}

pub fn hide_window(window: &Window) {
    if let Some(hwnd) = get_hwnd(window) {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

pub fn show_window(window: &Window) {
    if let Some(hwnd) = get_hwnd(window) {
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

pub fn toggle_visibility(hwnd: HWND) {
    unsafe {
        if IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_HIDE);
        } else {
            restore_window(hwnd);
        }
    }
}

use crate::platform::drag_n_drop::{DropContent, DropRegistration};

use windows::Win32::Foundation::E_HANDLE;
use windows_core::{Error, Result};

pub fn register_drop_target(
    window: &Window,
    on_drop: impl Fn(DropContent) + Send + Sync + 'static,
) -> Result<DropRegistration> {
    let hwnd = get_hwnd(window).ok_or_else(|| Error::from_hresult(E_HANDLE))?;

    DropRegistration::new(hwnd, on_drop)
}
