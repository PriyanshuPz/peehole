use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};

use windows_core::Result;

use std::{marker::PhantomData, rc::Rc};

pub(super) struct OleGuard {
    _thread_bound: PhantomData<Rc<()>>,
}

impl OleGuard {
    pub(super) fn new() -> Result<Self> {
        unsafe {
            OleInitialize(None)?;
        }

        Ok(Self {
            _thread_bound: PhantomData,
        })
    }
}

impl Drop for OleGuard {
    fn drop(&mut self) {
        unsafe {
            OleUninitialize();
        }
    }
}
