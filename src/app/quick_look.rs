use gpui::{
    AppContext, Bounds, Context, KeyDownEvent, Window, WindowBounds, WindowOptions, px, size,
};

use uuid::Uuid;

use crate::{
    app::state::{Page, PeeHole},
    error::AppError,
    views::quick_look::QuickLook,
};

impl PeeHole {
    pub fn open_quick_look(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if self.current_page != Page::Home || self.quick_look_opening {
            return;
        }

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .cloned()
        else {
            self.handle_error_with_title(
                "quick_look.open",
                "Failed to open Quick Look",
                &AppError::NotFound,
                cx,
            );

            return;
        };

        self.close_quick_look(cx);

        self.context_menu = None;
        self.cancel_pending_drag();
        self.quick_look_opening = true;

        tracing::debug!(
            item_id = %id,
            "Opening Quick Look window"
        );

        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);

        let owner = cx.entity().downgrade();

        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                is_resizable: true,
                is_movable: true,
                is_minimizable: false,
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    let preview = QuickLook::new(item, owner, cx);

                    preview.focus.focus(window, cx);

                    preview
                })
            },
        );

        cx.spawn(async move |this, cx| {
            match result.await {
                Ok(handle) => {
                    let update = this.update(cx, |this, cx| {
                        this.quick_look_opening = false;
                        this.quick_look = Some(handle);

                        tracing::debug!(
                            item_id = %id,
                            "Quick Look window opened"
                        );

                        cx.notify();
                    });

                    if update.is_ok() {
                        if let Err(error) = handle.update(cx, |preview, _, cx| {
                            preview.refresh_preview(cx);
                        }) {
                            tracing::debug!(
                                error = %error,
                                "Failed to initialize Quick Look preview"
                            );
                        }
                    }

                    if update.is_err() {
                        tracing::debug!(
                            item_id = %id,
                            "Quick Look owner unavailable"
                        );

                        // Avoid leaving an orphaned preview window.
                        if handle
                            .update(cx, |_, window, _| {
                                window.remove_window();
                            })
                            .is_err()
                        {
                            tracing::trace!("Quick Look window already unavailable");
                        }
                    }
                }

                Err(error) => {
                    tracing::debug!(
                        error = %error,
                        "GPUI Quick Look window creation failed"
                    );

                    let update = this.update(cx, |this, cx| {
                        this.quick_look_opening = false;

                        this.handle_error_with_title(
                            "quick_look.create",
                            "Failed to open Quick Look",
                            &AppError::QuickLookCreation,
                            cx,
                        );

                        cx.notify();
                    });

                    if update.is_err() {
                        tracing::warn!(
                            code = AppError::QuickLookCreation.code(),
                            "Quick Look error could not be delivered"
                        );
                    }
                }
            }
        })
        .detach();

        cx.notify();
    }

    pub fn close_quick_look(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.quick_look.take() else {
            return;
        };

        match handle.update(cx, |_, window, _| {
            window.remove_window();
        }) {
            Ok(()) => {
                tracing::debug!("Quick Look window closed");
            }

            Err(_) => {
                tracing::trace!("Quick Look window already unavailable");
            }
        }

        cx.notify();
    }

    pub fn handle_quick_look_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let modifiers = &event.keystroke.modifiers;

        if self.current_page != Page::Home
            || self.editor.is_active()
            || self.context_menu.is_some()
            || !self.selection.focus.is_focused(window)
            || event.keystroke.key != "space"
            || modifiers.control
            || modifiers.alt
            || modifiers.shift
            || modifiers.platform
        {
            return false;
        }

        if event.is_held || self.quick_look_opening {
            return true;
        }

        let Some(id) = self.selection.single() else {
            return false;
        };

        self.open_quick_look(id, cx);

        true
    }
}
