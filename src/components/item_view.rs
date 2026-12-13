use std::collections::HashSet;

use gpui::{Context, Entity, IntoElement, div, prelude::*};
use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::PeeHole,
    components::cards::{file_card::file_card, text_card::text_card},
    models::item::{Item, ItemContent},
};

pub fn items_view(
    items: &[Item],
    selected_items: &HashSet<Uuid>,
    editing_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id("items-grid")
        .size_full()
        .on_click(cx.listener(|this, _, window, cx| {
            if this.editing_item.is_some() {
                this.cancel_rename(window, cx);
                cx.stop_propagation();
            }
            this.selected_items.clear();
            this.selection_anchor = None;
            this.grid_focus.focus(window, cx);

            cx.notify();
        }))
        .flex()
        .flex_wrap()
        .content_start()
        .gap_2()
        .overflow_y_scroll()
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if this.editing_item.is_some() {
                if event.keystroke.key == "escape" {
                    this.cancel_rename(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            match event.keystroke.key.as_str() {
                "delete" => {
                    this.delete_selected();
                }

                "f2" => {
                    if this.selected_items.len() == 1 {
                        if let Some(id) = this.selected_items.iter().next().copied() {
                            this.start_rename(id, window, cx);
                        }
                    }
                }

                "a" if event.keystroke.modifiers.control => {
                    this.selected_items = this
                        .workspace
                        .active_session
                        .items
                        .iter()
                        .map(|item| item.id)
                        .collect();
                }

                "v" if event.keystroke.modifiers.control => {
                    if let Some(clipboard) = cx.read_from_clipboard() {
                        if let Some(text) = clipboard.text() {
                            this.add_text(text.to_string());
                        }
                    }
                }
                "escape" => {
                    this.selected_items.clear();
                    this.selection_anchor = None;
                }

                _ => return,
            }

            cx.stop_propagation();
            cx.notify();
        }))
        .children(items.iter().map(|item| {
            let selected = selected_items.contains(&item.id);

            let input = if editing_item == Some(item.id) {
                rename_input
            } else {
                None
            };

            match &item.content {
                ItemContent::File { path } => {
                    file_card(item, path, selected, input, cx).into_any_element()
                }

                ItemContent::Text { text } => {
                    text_card(item, text, selected, input, cx).into_any_element()
                }
            }
        }))
}
