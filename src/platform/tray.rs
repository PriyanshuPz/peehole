use gpui::Window;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};

use windows::Win32::UI::Shell::{
    DefSubclassProc, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW,
};

use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IDI_APPLICATION, LoadIconW,
    MF_SEPARATOR, MF_STRING, PostMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_CLOSE, WM_HOTKEY, WM_LBUTTONUP,
    WM_NCDESTROY, WM_NULL, WM_RBUTTONUP,
};

use windows::core::w;

use crate::platform::hotkey::{HOTKEY_ID, unregister_hotkey_hwnd};
use crate::platform::window::{get_hwnd, toggle_visibility};

const TRAY_ID: u32 = 1;
const SUBCLASS_ID: usize = 1;
const WM_TRAY_ICON: u32 = WM_APP + 1;

const MENU_OPEN: usize = 1001;
const MENU_QUIT: usize = 1002;

pub fn init_tray(window: &Window) -> bool {
    let Some(hwnd) = get_hwnd(window) else {
        return false;
    };

    unsafe {
        let Ok(icon) = LoadIconW(None, IDI_APPLICATION) else {
            return false;
        };

        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: icon,
            ..Default::default()
        };

        let tooltip: Vec<u16> = "Peehole".encode_utf16().collect();

        data.szTip[..tooltip.len()].copy_from_slice(&tooltip);

        if !SetWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID, 0).as_bool() {
            return false;
        }

        if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            let _ = RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID);

            return false;
        }

        true
    }
}

pub fn remove_tray(hwnd: HWND) {
    let data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        ..Default::default()
    };

    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

pub fn restore_window(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
}

unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass_id: usize,
    _ref_data: usize,
) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAY_ICON => {
                match lparam.0 as u32 {
                    WM_LBUTTONUP => {
                        restore_window(hwnd);
                    }

                    WM_RBUTTONUP => {
                        show_tray_menu(hwnd);
                    }

                    _ => {}
                }

                return LRESULT(0);
            }

            // WM_NCDESTROY => {
            //     remove_tray(hwnd);

            //     let _ = RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID);
            // }
            WM_HOTKEY if wparam.0 == HOTKEY_ID as usize => {
                toggle_visibility(hwnd, true, true);

                return LRESULT(0);
            }
            WM_NCDESTROY => {
                unregister_hotkey_hwnd(hwnd);

                remove_tray(hwnd);

                let _ = RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID);
            }
            _ => {}
        }

        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

pub fn show_tray_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN, w!("Open Peehole"));

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        let _ = AppendMenuW(menu, MF_STRING, MENU_QUIT, w!("Quit Peehole"));

        let mut cursor = POINT::default();

        if GetCursorPos(&mut cursor).is_err() {
            let _ = DestroyMenu(menu);
            return;
        }

        let _ = SetForegroundWindow(hwnd);

        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            None,
            hwnd,
            None,
        );

        let _ = DestroyMenu(menu);

        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));

        match command.0 as usize {
            MENU_OPEN => {
                restore_window(hwnd);
            }

            MENU_QUIT => {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }

            _ => {}
        }
    }
}
