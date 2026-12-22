use gpui::Window;

use windows::Win32::Foundation::HWND;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
    UnregisterHotKey, VK_SPACE,
};

use crate::{error::AppResult, models::settings::Hotkey, platform::window::get_hwnd};

pub const HOTKEY_ID: i32 = 2001;

fn hotkey_parts(hotkey: Hotkey) -> (HOT_KEY_MODIFIERS, u32) {
    match hotkey {
        Hotkey::CtrlShiftSpace => (MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_SPACE.0 as u32),

        Hotkey::CtrlAltSpace => (MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32),

        Hotkey::CtrlAltP => (MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'P' as u32),
    }
}

pub fn register_hotkey(window: &Window, hotkey: Hotkey) -> AppResult<()> {
    register_hotkey_hwnd(get_hwnd(window)?, hotkey)
}

pub fn register_hotkey_hwnd(hwnd: HWND, hotkey: Hotkey) -> AppResult<()> {
    let (modifiers, key) = hotkey_parts(hotkey);

    unsafe {
        RegisterHotKey(Some(hwnd), HOTKEY_ID, modifiers, key)?;
    }

    tracing::debug!(
        hotkey = ?hotkey,
        "Native hotkey registered"
    );

    Ok(())
}

pub fn unregister_hotkey(window: &Window) -> AppResult<()> {
    unregister_hotkey_hwnd(get_hwnd(window)?)
}

pub fn unregister_hotkey_hwnd(hwnd: HWND) -> AppResult<()> {
    unsafe {
        UnregisterHotKey(Some(hwnd), HOTKEY_ID)?;
    }

    tracing::debug!("Native hotkey unregistered");

    Ok(())
}
