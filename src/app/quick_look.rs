use gpui::{AppContext, Bounds, Context, WindowBounds, WindowOptions, px, size};
use uuid::Uuid;

use crate::{
    app::state::{Page, PeeHole},
    views::quick_look::QuickLook,
};

impl PeeHole {
    pub fn open_quick_look(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if self.current_page != Page::Home {
            return;
        }

        if let Some(handle) = self.quick_look.take() {
            let _ = handle.update(cx, |_, window, _| {
                window.remove_window();
            });
        }

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .cloned()
        else {
            return;
        };

        self.context_menu = None;
        self.cancel_pending_drag();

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

        cx.spawn(async move |this, cx| match result.await {
            Ok(handle) => {
                let _ = this.update(cx, |this, cx| {
                    this.quick_look = Some(handle);
                    cx.notify();
                });
            }

            Err(error) => {
                eprintln!("Failed to open Quick Look: {error}");
            }
        })
        .detach();
        cx.notify();
    }

    pub fn close_quick_look(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.quick_look.take() {
            let _ = handle.update(cx, |_, window, _| {
                window.remove_window();
            });
        }

        cx.notify();
    }

    pub fn handle_quick_look_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut gpui::Window,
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

        if event.is_held {
            return true;
        }

        let Some(id) = self.selection.single() else {
            return false;
        };

        self.open_quick_look(id, cx);

        true
    }
}
