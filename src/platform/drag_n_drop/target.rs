use windows::Win32::{
    Foundation::POINTL,
    System::{
        Com::IDataObject,
        Ole::{DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl},
        SystemServices::MODIFIERKEYS_FLAGS,
    },
};

use std::sync::atomic::{AtomicBool, Ordering};

use super::DropContent;
use super::data::has_content;
use crate::platform::drag_n_drop::data::extract_content;

use windows_core::{Ref, Result, implement};

#[implement(IDropTarget)]
struct NativeDropTarget {
    accepts_content: AtomicBool,
    on_drop: Box<dyn Fn(DropContent) + Send + Sync>,
}

impl NativeDropTarget {
    fn new(on_drop: impl Fn(DropContent) + Send + Sync + 'static) -> Self {
        Self {
            accepts_content: AtomicBool::new(false),
            on_drop: Box::new(on_drop),
        }
    }

    fn drop_effect(&self, effect: *mut DROPEFFECT) {
        unsafe {
            if let Some(effect) = effect.as_mut() {
                *effect = if self.accepts_content.load(Ordering::Relaxed)
                    && effect.contains(DROPEFFECT_COPY)
                {
                    DROPEFFECT_COPY
                } else {
                    DROPEFFECT_NONE
                };
            }
        }
    }
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for NativeDropTarget_Impl {
    fn DragEnter(
        &self,
        data: Ref<'_, IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        self.accepts_content
            .store(data.as_ref().is_some_and(has_content), Ordering::Relaxed);

        self.drop_effect(effect);

        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.drop_effect(effect);

        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        self.accepts_content.store(false, Ordering::Relaxed);

        Ok(())
    }
    fn Drop(
        &self,
        data: Ref<'_, IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        self.accepts_content.store(false, Ordering::Relaxed);

        let Some(effect) = (unsafe { effect.as_mut() }) else {
            return Ok(());
        };

        let copy_allowed = effect.contains(DROPEFFECT_COPY);

        *effect = DROPEFFECT_NONE;

        if !copy_allowed {
            return Ok(());
        }

        let Some(data) = data.as_ref() else {
            return Ok(());
        };

        let Some(content) = extract_content(data) else {
            return Ok(());
        };

        (self.on_drop)(content);

        *effect = DROPEFFECT_COPY;

        Ok(())
    }
}

pub(super) fn create_drop_target(
    on_drop: impl Fn(DropContent) + Send + Sync + 'static,
) -> IDropTarget {
    NativeDropTarget::new(on_drop).into()
}
