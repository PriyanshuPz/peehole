use gpui::Window;

use windows::Win32::Foundation::HWND;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
    UnregisterHotKey, VK_SPACE,
};

use crate::{models::settings::Hotkey, platform::window::get_hwnd};

pub const HOTKEY_ID: i32 = 2001;

fn hotkey_parts(hotkey: Hotkey) -> (HOT_KEY_MODIFIERS, u32) {
    match hotkey {
        Hotkey::CtrlShiftSpace => (MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_SPACE.0 as u32),

        Hotkey::CtrlAltSpace => (MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32),

        Hotkey::CtrlAltP => (MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'P' as u32),
    }
}

pub fn register_hotkey(window: &Window, hotkey: Hotkey) -> bool {
    let Some(hwnd) = get_hwnd(window) else {
        return false;
    };

    let (modifiers, key) = hotkey_parts(hotkey);

    unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, modifiers, key).is_ok() }
}

pub fn unregister_hotkey(window: &Window) {
    if let Some(hwnd) = get_hwnd(window) {
        unregister_hotkey_hwnd(hwnd);
    }
}

pub fn unregister_hotkey_hwnd(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
    }
}
