use std::{marker::PhantomData, rc::Rc};

use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};

use crate::error::AppResult;

pub(super) struct OleGuard {
    _thread_bound: PhantomData<Rc<()>>,
}

impl OleGuard {
    pub(super) fn new() -> AppResult<Self> {
        unsafe {
            OleInitialize(None)?;
        }

        tracing::trace!("OLE initialized");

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

        tracing::trace!("OLE uninitialized");
    }
}
