use std::collections::HashSet;

use gpui::{Context, Entity, FocusHandle, IntoElement, div, prelude::*};
use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{app::PeeHole, components::file_card::file_card, models::item::Item};

pub fn items_view(
    items: &[Item],
    selected_items: &HashSet<Uuid>,
    focus: &FocusHandle,
    editing_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id("items-grid")
        .track_focus(focus)
        .size_full()
        .on_click(cx.listener(|this, _, window, cx| {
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
            println!(
                "Key: {:?}, selected: {}, editing: {:?}",
                event.keystroke.key,
                this.selected_items.len(),
                this.editing_item,
            );
            if this.editing_item.is_some() {
                if event.keystroke.key == "escape" {
                    this.editing_item = None;
                    cx.stop_propagation();
                    cx.notify();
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
            file_card(
                item,
                selected_items.contains(&item.id),
                if editing_item == Some(item.id) {
                    rename_input
                } else {
                    None
                },
                cx,
            )
        }))
}
