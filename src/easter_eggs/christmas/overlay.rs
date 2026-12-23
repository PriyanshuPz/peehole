use std::{marker::PhantomData, rc::Rc};

use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, GetClassInfoW, IsWindow,
            IsWindowVisible, MA_NOACTIVATE, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
            SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos, ShowWindow, WM_LBUTTONUP,
            WM_MOUSEACTIVATE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            WS_POPUP,
        },
    },
    core::w,
};

use crate::{
    error::{AppResult, report_error},
    platform::{
        events::{self, NativeEvent},
        window::{is_window_visible, window_rect, window_scale_factor},
    },
};

use super::{bitmap::render_hat, hat::HatBounds};

pub struct HatWindow {
    hwnd: HWND,
    owner: HWND,
    bounds: Option<HatBounds>,

    // HWND operations must remain on the creating thread.
    _thread: PhantomData<Rc<()>>,
}

impl HatWindow {
    pub fn new(owner: HWND) -> AppResult<Self> {
        let module = unsafe { GetModuleHandleW(None)? };
        let instance = HINSTANCE(module.0);

        register_window_class(instance)?;

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("PeeHole.ChristmasHat"),
                w!(""),
                WS_POPUP,
                0,
                0,
                0,
                0,
                Some(owner),
                None,
                Some(instance),
                None,
            )?
        };

        let mut overlay = Self {
            hwnd,
            owner,
            bounds: None,
            _thread: PhantomData,
        };

        overlay.sync()?;

        tracing::debug!("Christmas hat window created");

        Ok(overlay)
    }

    pub fn sync(&mut self) -> AppResult<()> {
        match self.sync_inner() {
            Ok(()) => Ok(()),

            Err(error) => {
                self.hide();

                // Force bitmap regeneration on the next sync.
                self.bounds = None;

                Err(error)
            }
        }
    }

    fn sync_inner(&mut self) -> AppResult<()> {
        if !is_window_visible(self.owner) {
            self.hide();

            return Ok(());
        }

        let bounds =
            HatBounds::from_owner(window_rect(self.owner)?, window_scale_factor(self.owner));

        match self.bounds {
            // Nothing changed.
            Some(previous) if previous == bounds => {}

            // Position changed without a DPI change.
            Some(previous)
                if previous.width == bounds.width && previous.height == bounds.height =>
            {
                self.reposition(bounds)?;
            }

            // Initial rendering or DPI change.
            _ => {
                render_hat(self.hwnd, bounds)?;

                tracing::trace!(
                    width = bounds.width,
                    height = bounds.height,
                    "Christmas hat bitmap rendered"
                );
            }
        }

        self.bounds = Some(bounds);

        self.show();

        Ok(())
    }

    fn reposition(&self, bounds: HatBounds) -> AppResult<()> {
        unsafe {
            SetWindowPos(
                self.hwnd,
                None,
                bounds.x,
                bounds.y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
            )?;
        }

        Ok(())
    }

    fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }

    fn show(&self) {
        if self.is_visible() {
            return;
        }

        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn hide(&self) {
        if !self.is_visible() {
            return;
        }

        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for HatWindow {
    fn drop(&mut self) {
        unsafe {
            if IsWindow(Some(self.hwnd)).as_bool() {
                if let Err(error) = DestroyWindow(self.hwnd) {
                    report_error("christmas.hat.destroy", &error.into());

                    return;
                }
            }
        }

        tracing::debug!("Christmas hat window released");
    }
}

fn register_window_class(instance: HINSTANCE) -> AppResult<()> {
    unsafe {
        let mut existing = WNDCLASSW::default();

        if GetClassInfoW(Some(instance), w!("PeeHole.ChristmasHat"), &mut existing).is_ok() {
            return Ok(());
        }

        let class = WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(hat_proc),
            lpszClassName: w!("PeeHole.ChristmasHat"),
            ..Default::default()
        };

        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread().into());
        }
    }

    Ok(())
}

unsafe extern "system" fn hat_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),

        WM_LBUTTONUP => {
            events::emit(NativeEvent::ChristmasHatClicked);

            LRESULT(0)
        }

        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
