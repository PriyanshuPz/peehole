use crate::app::state::PeeHole;
use crate::{
    models::{
        context_menu::{ContextMenuAction, ContextMenuState, ContextMenuTarget},
        item::ItemContent,
    },
    platform::drag_n_drop::DropContent,
};
use gpui::{ClipboardItem, Context, Pixels, Point, Window};
use uuid::Uuid;

impl PeeHole {
    pub fn open_item_context_menu(
        &mut self,
        id: Uuid,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editing_text_item.is_some() || self.renaming_item.is_some() {
            return;
        }

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        let target = match &item.content {
            ItemContent::File { .. } => ContextMenuTarget::File(id),

            ItemContent::Text { .. } => ContextMenuTarget::Text(id),
        };

        self.cancel_pending_drag();

        if !self.selection.items.contains(&id) {
            self.selection.items.clear();
            self.selection.items.insert(id);
            self.selection.anchor = Some(id);
        }

        let target = if self.selection.items.len() > 1 {
            ContextMenuTarget::Selection
        } else {
            target
        };

        self.context_menu = Some(ContextMenuState { target, position });

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    pub fn open_workspace_context_menu(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editing_text_item.is_some() || self.renaming_item.is_some() {
            return;
        }

        self.cancel_pending_drag();

        self.context_menu = Some(ContextMenuState {
            target: ContextMenuTarget::Workspace,
            position,
        });

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    pub fn execute_context_menu_action(
        &mut self,
        action: ContextMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.context_menu.take() else {
            return;
        };

        let item_id = match menu.target {
            ContextMenuTarget::File(id) | ContextMenuTarget::Text(id) => Some(id),

            _ => None,
        };

        match action {
            ContextMenuAction::Open => {
                if let Some(id) = item_id {
                    self.open_item(id, cx);
                }
            }

            ContextMenuAction::Rename => {
                if let Some(id) = item_id {
                    self.start_rename(id, window, cx);
                }
            }

            ContextMenuAction::EditText => {
                if let Some(id) = item_id {
                    self.start_text_edit(id, window, cx);
                }
            }

            ContextMenuAction::Remove => {
                self.delete_selected();
            }

            ContextMenuAction::CopyText => {
                if let Some(id) = item_id {
                    if let Some(item) = self
                        .workspace
                        .active_session
                        .items
                        .iter()
                        .find(|item| item.id == id)
                    {
                        if let ItemContent::Text { text } = &item.content {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                        }
                    }
                }
            }

            ContextMenuAction::CopyPath => {
                if let Some(id) = item_id {
                    if let Some(item) = self
                        .workspace
                        .active_session
                        .items
                        .iter()
                        .find(|item| item.id == id)
                    {
                        if let ItemContent::File { path } = &item.content {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                path.to_string_lossy().into_owned(),
                            ));
                        }
                    }
                }
            }

            ContextMenuAction::OpenLocation => {
                if let Some(id) = item_id {
                    self.open_file_location(id);
                }
            }

            ContextMenuAction::Paste => {
                if let Some(clipboard) = cx.read_from_clipboard() {
                    if let Some(text) = clipboard.text() {
                        self.handle_drop(DropContent::Text(text.to_string()), cx);
                    }
                }
            }

            ContextMenuAction::SelectAll => {
                self.select_all_visible();
            }
        }

        cx.notify();
    }

    pub fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        self.context_menu = None;
        cx.notify();
    }
}
