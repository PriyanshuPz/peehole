use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::{
    Foundation::{E_FAIL, E_POINTER, POINTL},
    System::{
        Com::IDataObject,
        Ole::{DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl},
        SystemServices::MODIFIERKEYS_FLAGS,
    },
};

use windows_core::{Error, Ref, Result, implement};

use crate::{error::AppError, platform::events};

use super::{
    DropContent,
    data::{extract_content, has_content},
};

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

    fn drop_effect(&self, effect: *mut DROPEFFECT) -> Result<()> {
        let effect = unsafe { effect.as_mut() }.ok_or_else(|| Error::from_hresult(E_POINTER))?;

        *effect =
            if self.accepts_content.load(Ordering::Relaxed) && effect.contains(DROPEFFECT_COPY) {
                DROPEFFECT_COPY
            } else {
                DROPEFFECT_NONE
            };

        Ok(())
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

        self.drop_effect(effect)
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.drop_effect(effect)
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

        let effect = unsafe { effect.as_mut() }.ok_or_else(|| Error::from_hresult(E_POINTER))?;

        let copy_allowed = effect.contains(DROPEFFECT_COPY);

        // Reject the drop unless extraction succeeds.
        *effect = DROPEFFECT_NONE;

        if !copy_allowed {
            return Ok(());
        }

        let data = data
            .as_ref()
            .ok_or_else(|| Error::from_hresult(E_POINTER))?;

        match extract_content(data) {
            Ok(Some(content)) => {
                match &content {
                    DropContent::Files(paths) => {
                        tracing::debug!(file_count = paths.len(), "Native file drop received");
                    }

                    DropContent::Text(text) => {
                        tracing::debug!(text_length = text.len(), "Native text drop received");
                    }
                }

                (self.on_drop)(content);

                *effect = DROPEFFECT_COPY;

                Ok(())
            }

            Ok(None) => {
                tracing::trace!("Native drop contained no supported content");

                Ok(())
            }

            Err(error) => {
                let hresult = match &error {
                    AppError::Windows(source) => source.code(),
                    _ => E_FAIL,
                };

                events::emit_error(
                    "drag.drop.extract",
                    "Failed to receive dropped content",
                    error,
                );

                Err(Error::from_hresult(hresult))
            }
        }
    }
}

pub(super) fn create_drop_target(
    on_drop: impl Fn(DropContent) + Send + Sync + 'static,
) -> IDropTarget {
    NativeDropTarget::new(on_drop).into()
}
