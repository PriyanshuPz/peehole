use gpui::Window;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};

use windows::Win32::System::LibraryLoader::GetModuleHandleW;

use windows::Win32::UI::Shell::{
    DefSubclassProc, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW,
};

use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HICON, HMENU, IDI_APPLICATION,
    LoadIconW, MF_SEPARATOR, MF_STRING, PostMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_CLOSE, WM_HOTKEY, WM_LBUTTONUP,
    WM_NCDESTROY, WM_NULL, WM_RBUTTONUP,
};

use windows::core::w;
use windows_core::PCWSTR;

use crate::{
    error::{AppError, AppResult, report_error},
    platform::{
        drag_n_drop::{WM_NATIVE_DRAG, execute_pending_drag},
        events::{self, NativeEvent},
        hotkey::{HOTKEY_ID, unregister_hotkey_hwnd},
        window::{get_hwnd, toggle_visibility},
    },
};

const TRAY_ID: u32 = 1;
const SUBCLASS_ID: usize = 1;
const WM_TRAY_ICON: u32 = WM_APP + 1;

const MENU_OPEN: usize = 1001;
const MENU_QUIT: usize = 1002;

// Icon

fn load_tray_icon() -> AppResult<HICON> {
    unsafe {
        let module = GetModuleHandleW(None)?;

        match LoadIconW(Some(module.into()), PCWSTR(1usize as *const u16)) {
            Ok(icon) => Ok(icon),

            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "Failed to load application icon; using fallback"
                );

                Ok(LoadIconW(None, IDI_APPLICATION)?)
            }
        }
    }
}

// Initialization

pub fn init_tray(window: &Window) -> AppResult<()> {
    let hwnd = get_hwnd(window)?;
    let icon = load_tray_icon()?;

    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY_ICON,
        hIcon: icon,
        ..Default::default()
    };

    let tooltip: Vec<u16> = "PeeHole".encode_utf16().collect();

    data.szTip[..tooltip.len()].copy_from_slice(&tooltip);

    unsafe {
        if !SetWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID, 0).as_bool() {
            return Err(AppError::WindowSubclass);
        }

        let registered = Shell_NotifyIconW(NIM_MODIFY, &data).as_bool()
            || Shell_NotifyIconW(NIM_ADD, &data).as_bool();

        if !registered {
            if !RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID).as_bool() {
                tracing::warn!("Failed to remove window subclass after tray failure");
            }

            return Err(AppError::TrayRegistration);
        }
    }

    tracing::info!("System tray registered");

    Ok(())
}

// Cleanup

pub fn remove_tray(hwnd: HWND) -> AppResult<()> {
    let data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        ..Default::default()
    };

    unsafe {
        if !Shell_NotifyIconW(NIM_DELETE, &data).as_bool() {
            return Err(AppError::TrayRemoval);
        }
    }

    tracing::debug!("System tray removed");

    Ok(())
}

// Window restoration

pub fn restore_window(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);

        if !SetForegroundWindow(hwnd).as_bool() {
            tracing::debug!("Windows denied foreground activation");
        }
    }
}

// Native window callback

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
                        if let Err(error) = show_tray_menu(hwnd) {
                            events::emit_error("tray.menu", "Failed to open tray menu", error);
                        }
                    }

                    _ => {}
                }

                return LRESULT(0);
            }

            WM_HOTKEY if wparam.0 == HOTKEY_ID as usize => {
                match toggle_visibility(hwnd, true, true) {
                    Ok(true) => {
                        events::emit(NativeEvent::HotkeyOpened);
                    }

                    Ok(false) => {
                        events::emit(NativeEvent::HotkeyHidden);
                    }

                    Err(error) => {
                        events::emit_error(
                            "hotkey.visibility",
                            "Failed to toggle window visibility",
                            error,
                        );
                    }
                }

                return LRESULT(0);
            }

            WM_NCDESTROY => {
                if let Err(error) = unregister_hotkey_hwnd(hwnd) {
                    match &error {
                        AppError::Windows(source) if source.code().0 as u32 == 0x8007058B => {
                            tracing::debug!("No registered hotkey to remove");
                        }

                        _ => {
                            report_error("hotkey.shutdown", &error);
                        }
                    }
                }

                if let Err(error) = remove_tray(hwnd) {
                    report_error("tray.remove", &error);
                }

                events::shutdown();

                if !RemoveWindowSubclass(hwnd, Some(tray_proc), SUBCLASS_ID).as_bool() {
                    tracing::warn!("Failed to remove native window subclass");
                }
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

// Native menu resource

struct TrayMenu(HMENU);

impl TrayMenu {
    fn new() -> AppResult<Self> {
        unsafe { Ok(Self(CreatePopupMenu()?)) }
    }
}

impl Drop for TrayMenu {
    fn drop(&mut self) {
        unsafe {
            if let Err(error) = DestroyMenu(self.0) {
                tracing::warn!(
                    error = %error,
                    "Failed to destroy native tray menu"
                );
            }
        }
    }
}

// Context menu

pub fn show_tray_menu(hwnd: HWND) -> AppResult<()> {
    let menu = TrayMenu::new()?;

    unsafe {
        AppendMenuW(menu.0, MF_STRING, MENU_OPEN, w!("Open PeeHole"))?;

        AppendMenuW(menu.0, MF_SEPARATOR, 0, None)?;

        AppendMenuW(menu.0, MF_STRING, MENU_QUIT, w!("Quit PeeHole"))?;

        let mut cursor = POINT::default();

        GetCursorPos(&mut cursor)?;

        let _ = SetForegroundWindow(hwnd);

        let command = TrackPopupMenu(
            menu.0,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            cursor.x,
            cursor.y,
            None,
            hwnd,
            None,
        );

        PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0))?;

        match command.0 as usize {
            MENU_OPEN => {
                restore_window(hwnd);
            }

            MENU_QUIT => {
                PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
            }

            _ => {}
        }
    }

    Ok(())
}
