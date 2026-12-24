use gpui::{Context, KeyDownEvent, Window};

use crate::{
    app::state::{Page, PeeHole},
    error::report_error,
    models::settings::SearchAction,
    platform::drag_n_drop::{DragMode, clipboard::copy_item},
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

                self.execute_search_action(id, window, cx);

                cx.notify();

                true
            }

            _ => false,
        }
    }
    fn execute_search_action(
        &mut self,
        id: uuid::Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

        let action = self.settings.settings.search_actions.resolve(&item);

        tracing::debug!(
            item_id = %id,
            action = ?action,
            "Executing search action"
        );

        match action {
            SearchAction::Open => {
                self.open_item(id, cx);
            }

            SearchAction::Copy => {
                if let Err(error) = copy_item(&item) {
                    report_error("search.copy", &error);
                }
            }

            SearchAction::Drag => {
                self.start_native_drag(id, DragMode::Keyboard, window, cx);
            }
        }
    }
}
