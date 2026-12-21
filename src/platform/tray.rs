use gpui::Window;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};

use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    DefSubclassProc, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW,
};

use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IDI_APPLICATION, LoadIconW,
    MF_SEPARATOR, MF_STRING, PostMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_CLOSE, WM_HOTKEY, WM_LBUTTONUP,
    WM_NCDESTROY, WM_NULL, WM_RBUTTONUP,
};

use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::core::w;
use windows_core::PCWSTR;

use crate::platform::drag_n_drop::{WM_NATIVE_DRAG, execute_pending_drag};
use crate::platform::events::{self, NativeEvent};
use crate::platform::hotkey::{HOTKEY_ID, unregister_hotkey_hwnd};
use crate::platform::window::{get_hwnd, toggle_visibility};

const TRAY_ID: u32 = 1;
const SUBCLASS_ID: usize = 1;
const WM_TRAY_ICON: u32 = WM_APP + 1;

const MENU_OPEN: usize = 1001;
const MENU_QUIT: usize = 1002;

fn load_tray_icon() -> windows::core::Result<HICON> {
    unsafe {
        let module = GetModuleHandleW(None)?;

        LoadIconW(Some(module.into()), PCWSTR(1usize as *const u16))
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
    }
}

pub fn init_tray(window: &Window) -> bool {
    let Some(hwnd) = get_hwnd(window) else {
        eprintln!("[tray] Failed to obtain HWND");
        return false;
    };

    unsafe {
        let icon = match load_tray_icon() {
            Ok(icon) => icon,
            Err(err) => {
                eprintln!("[tray] Failed to load icon: {err}");
                return false;
            }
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
            eprintln!("[tray] Failed to subclass window");
            return false;
        }
        if !Shell_NotifyIconW(NIM_MODIFY, &data).as_bool()
            && !Shell_NotifyIconW(NIM_ADD, &data).as_bool()
        {
            eprintln!(
                "[tray] Registration failed: hwnd={:?}, icon={:?}, id={}",
                hwnd, icon, TRAY_ID
            );

            let _ = RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID);

            return false;
        }

        println!("[tray] Successfully registered");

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
                if toggle_visibility(hwnd, true, true) {
                    events::emit(NativeEvent::HotkeyOpened);
                } else {
                    events::emit(NativeEvent::HotkeyHidden);
                }

                return LRESULT(0);
            }

            WM_NCDESTROY => {
                unregister_hotkey_hwnd(hwnd);

                remove_tray(hwnd);

                events::shutdown();

                let _ = RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID);
            }

            WM_NATIVE_DRAG => {
                execute_pending_drag();

                return LRESULT(0);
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
