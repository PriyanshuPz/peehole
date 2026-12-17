use std::collections::HashSet;

use gpui::{
    AnyElement, Context, Entity, FocusHandle, IntoElement, ParentElement, div, prelude::*, px,
};

use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::PeeHole,
    components::{
        cards::{
            card_size::{CELL_WIDTH, FILE_HEIGHT, FULL_WIDTH, GAP, text_card_size},
            file_card::file_card,
            text_card::text_card,
        },
        item_card::card_label,
    },
    models::item::{Item, ItemContent},
};

fn flush_columns(
    rows: &mut Vec<AnyElement>,
    left: &mut Vec<AnyElement>,
    right: &mut Vec<AnyElement>,
) {
    if left.is_empty() && right.is_empty() {
        return;
    }

    rows.push(
        div()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(GAP))
            .child(
                div()
                    .w(px(CELL_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .children(std::mem::take(left)),
            )
            .child(
                div()
                    .w(px(CELL_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .children(std::mem::take(right)),
            )
            .into_any_element(),
    );
}

pub fn items_view(
    items: &[Item],
    selected_items: &HashSet<Uuid>,
    editing_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    grid_focus: &FocusHandle,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let mut rows = Vec::<AnyElement>::new();

    let mut left = Vec::<AnyElement>::new();
    let mut right = Vec::<AnyElement>::new();

    let mut left_height = 0.0_f32;
    let mut right_height = 0.0_f32;

    for item in items {
        let selected = selected_items.contains(&item.id);

        let item_rename_input = if editing_item == Some(item.id) {
            rename_input
        } else {
            None
        };

        let (width, height) = match &item.content {
            ItemContent::File { .. } => (CELL_WIDTH, FILE_HEIGHT),

            ItemContent::Text { text } => {
                let (w, h, _) = text_card_size(text.chars().count());
                (w, h)
            }
        };
        let label = div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(card_label(item, item_rename_input, cx))
            .into_any_element();

        let card = match &item.content {
            ItemContent::File { path } => file_card(item, path, selected, cx)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .gap_1()
                        .child(card_label(item, item_rename_input, cx)),
                )
                .into_any_element(),

            ItemContent::Text { text } => text_card(item, text, selected, cx).into_any_element(),
        };

        let card = div()
            .w(px(width))
            .h(px(height))
            .flex_shrink_0()
            .overflow_hidden()
            .child(card)
            .into_any_element();

        if width >= FULL_WIDTH {
            flush_columns(&mut rows, &mut left, &mut right);

            left_height = 0.0;
            right_height = 0.0;

            rows.push(card);
        } else if left_height <= right_height {
            left.push(card);
            left_height += height + GAP;
        } else {
            right.push(card);
            right_height += height + GAP;
        }
    }

    flush_columns(&mut rows, &mut left, &mut right);

    div()
        .id("items-grid")
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
        .track_focus(grid_focus)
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
        .child(
            div()
                .w(px(FULL_WIDTH))
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(GAP))
                .children(rows),
        )
}
