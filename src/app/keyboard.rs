use gpui::{Context, KeyDownEvent, Window};

use crate::{
    app::state::{Page, PeeHole},
    platform::drag_n_drop::DragMode,
};

impl PeeHole {
    pub fn handle_workspace_keyboard(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.current_page != Page::Home || self.editor.is_active() || self.context_menu.is_some()
        {
            return false;
        }

        let key = event.keystroke.key.as_str();
        let modifiers = &event.keystroke.modifiers;

        if modifiers.control || modifiers.alt || modifiers.platform {
            return false;
        }

        match key {
            "tab" => {
                let direction = if modifiers.shift { -1 } else { 1 };

                self.navigate_selection(direction, cx);

                self.selection.focus.focus(window, cx);

                true
            }

            "enter" if !modifiers.shift => {
                if event.is_held {
                    return true;
                }

                let ids = self.visible_item_ids();

                let id = if ids.len() == 1 {
                    Some(ids[0])
                } else {
                    self.selection.single().filter(|id| ids.contains(id))
                };

                let Some(id) = id else {
                    return false;
                };

                self.selection.select(id, &ids, false, false);

                self.selection.focus.focus(window, cx);

                self.start_native_drag(id, DragMode::Keyboard, window, cx);

                cx.notify();

                true
            }

            _ => false,
        }
    }
}
