use windows::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
    UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{
            GetCursorPos, GetWindowRect, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
            SetWindowPos,
        },
    },
};

use windows_core::Result;

const CURSOR_OFFSET: i32 = 12;

pub fn move_window_to_cursor(hwnd: HWND) -> Result<()> {
    unsafe {
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;

        let mut window_rect = RECT::default();
        GetWindowRect(hwnd, &mut window_rect)?;

        let width = window_rect.right - window_rect.left;
        let height = window_rect.bottom - window_rect.top;

        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);

        let mut monitor_info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };

        GetMonitorInfoW(monitor, &mut monitor_info).ok()?;

        let work_area = monitor_info.rcWork;

        let (x, y) = calculate_position(cursor, width, height, work_area);

        SetWindowPos(
            hwnd,
            None,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )?;

        Ok(())
    }
}

pub const COMPACT_WIDTH: i32 = 320;
pub const COMPACT_HEIGHT: i32 = 480;

pub fn resize_window_compact(hwnd: HWND) -> Result<()> {
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96);

        let scale = dpi as f32 / 96.0;

        let width = (COMPACT_WIDTH as f32 * scale).round() as i32;

        let height = (COMPACT_HEIGHT as f32 * scale).round() as i32;

        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            width,
            height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )?;

        Ok(())
    }
}

fn calculate_position(cursor: POINT, width: i32, height: i32, work_area: RECT) -> (i32, i32) {
    let mut x = cursor.x + CURSOR_OFFSET;
    let mut y = cursor.y + CURSOR_OFFSET;

    // Not enough space on the right.
    if x + width > work_area.right {
        x = cursor.x - width - CURSOR_OFFSET;
    }

    // Not enough space below.
    if y + height > work_area.bottom {
        y = cursor.y - height - CURSOR_OFFSET;
    }

    let max_x = (work_area.right - width).max(work_area.left);

    let max_y = (work_area.bottom - height).max(work_area.top);

    x = x.clamp(work_area.left, max_x);
    y = y.clamp(work_area.top, max_y);

    (x, y)
}
