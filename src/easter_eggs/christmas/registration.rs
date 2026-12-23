use std::{cell::RefCell, collections::HashMap, marker::PhantomData, rc::Rc};

use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            WM_DPICHANGED, WM_NCDESTROY, WM_SHOWWINDOW, WM_SIZE, WM_WINDOWPOSCHANGED,
        },
    },
};

use crate::error::{AppError, AppResult, report_error};

use super::overlay::HatWindow;

const SUBCLASS_ID: usize = 0xC251;

thread_local! {
    static HATS: RefCell<HashMap<usize, HatWindow>> =
        RefCell::new(HashMap::new());
}

fn owner_key(hwnd: HWND) -> usize {
    hwnd.0 as usize
}

pub struct HatRegistration {
    owner: HWND,
    _thread: PhantomData<Rc<()>>,
}

impl HatRegistration {
    pub fn new(owner: HWND) -> AppResult<Self> {
        let hat = HatWindow::new(owner)?;

        unsafe {
            if !SetWindowSubclass(owner, Some(christmas_proc), SUBCLASS_ID, 0).as_bool() {
                return Err(AppError::WindowSubclass);
            }
        }

        HATS.with(|hats| {
            hats.borrow_mut().insert(owner_key(owner), hat);
        });

        tracing::debug!("Christmas window subclass registered");

        Ok(Self {
            owner,
            _thread: PhantomData,
        })
    }
}

impl Drop for HatRegistration {
    fn drop(&mut self) {
        unregister(self.owner);
    }
}

fn unregister(owner: HWND) {
    // Remove ownership before destroying the native window.
    let hat = HATS
        .try_with(|hats| {
            hats.try_borrow_mut()
                .ok()
                .and_then(|mut hats| hats.remove(&owner_key(owner)))
        })
        .ok()
        .flatten();

    let Some(hat) = hat else {
        return;
    };

    unsafe {
        if !RemoveWindowSubclass(owner, Some(christmas_proc), SUBCLASS_ID).as_bool() {
            tracing::warn!("Failed to remove Christmas window subclass");
        }
    }

    drop(hat);

    tracing::debug!("Christmas overlay unregistered");
}

fn sync_hat(owner: HWND) {
    let result = HATS.try_with(|hats| {
        let Ok(mut hats) = hats.try_borrow_mut() else {
            return;
        };

        let Some(hat) = hats.get_mut(&owner_key(owner)) else {
            return;
        };

        if let Err(error) = hat.sync() {
            report_error("christmas.hat.sync", &error);
        }
    });

    if result.is_err() {
        tracing::trace!("Christmas registry is unavailable");
    }
}

unsafe extern "system" fn christmas_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _subclass_id: usize,
    _ref_data: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        unregister(hwnd);

        return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    }

    // Let the owner finish processing its geometry first.
    let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };

    match msg {
        WM_WINDOWPOSCHANGED | WM_DPICHANGED | WM_SHOWWINDOW | WM_SIZE => {
            sync_hat(hwnd);
        }

        _ => {}
    }

    result
}
