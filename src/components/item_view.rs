use std::collections::HashSet;

use gpui::{
    AnyElement, Context, Entity, FocusHandle, IntoElement, MouseButton, ParentElement, Window, div,
    prelude::*, px,
};

use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::PeeHole,
    components::{
        cards::{
            card_size::{GAP, GridLayout},
            file_card::file_card,
            text_card::text_card,
        },
        item_card::card_label,
    },
    models::item::{Item, ItemContent},
};

fn flush_columns(rows: &mut Vec<AnyElement>, columns: &mut [Vec<AnyElement>]) {
    if columns.iter().all(|column| column.is_empty()) {
        return;
    }

    rows.push(
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(GAP))
            .children(columns.iter_mut().map(|column| {
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .children(std::mem::take(column))
            }))
            .into_any_element(),
    );
}

pub fn items_view(
    items: &[Item],
    grid_focus: &FocusHandle,
    selected_items: &HashSet<Uuid>,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    window: &Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    const PADDING: f32 = 12.0;

    let layout = GridLayout::new(f32::from(window.viewport_size().width));

    let column_count = layout.columns;

    let mut rows = Vec::<AnyElement>::new();

    let mut columns: Vec<Vec<AnyElement>> = (0..column_count).map(|_| Vec::new()).collect();

    let mut column_heights = vec![0.0_f32; column_count];

    for item in items {
        let selected = selected_items.contains(&item.id);

        let item_rename_input = if renaming_item == Some(item.id) {
            rename_input
        } else {
            None
        };

        let mut size = match &item.content {
            ItemContent::File { .. } => layout.file_size(),

            ItemContent::Text { text } => layout.text_size(text),
        };

        if matches!(&item.content, ItemContent::Text { .. }) && item_rename_input.is_some() {
            size.height = size.height.max(280.0);
        }

        let card = match &item.content {
            ItemContent::File { path } => file_card(item, path, selected, cx)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .child(card_label(item, item_rename_input, cx)),
                )
                .into_any_element(),

            ItemContent::Text { text } => {
                text_card(item, text, selected, size.preview_limit, cx).into_any_element()
            }
        };

        let card = div()
            .w_full()
            .h(px(size.height))
            .min_w_0()
            .flex_shrink_0()
            .overflow_hidden()
            .child(card)
            .into_any_element();

        if size.full_width {
            flush_columns(&mut rows, &mut columns);

            column_heights.fill(0.0);

            rows.push(card);
        } else {
            let shortest_column = column_heights
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.total_cmp(b))
                .map(|(index, _)| index)
                .unwrap_or(0);

            columns[shortest_column].push(card);

            column_heights[shortest_column] += size.height + GAP;
        }
    }

    flush_columns(&mut rows, &mut columns);

    div()
        .id("items-grid")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .items_start()
        .p(px(PADDING))
        .overflow_x_hidden()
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
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                this.open_workspace_context_menu(event.position, window, cx);
            }),
        )
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if this.rename_input.is_some() {
                if event.keystroke.key == "escape" {
                    this.cancel_rename(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            if this.editing_text_item.is_some() {
                if event.keystroke.key == "escape" {
                    this.cancel_text_edit(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            if this.context_menu.is_some() {
                if event.keystroke.key == "escape" {
                    this.close_context_menu(cx);
                }

                cx.stop_propagation();
                return;
            }

            match event.keystroke.key.as_str() {
                "delete" => {
                    this.delete_selected();
                }

                "f2" => {
                    if this.selected_items.len() == 1 {
                        if let Some(id) = this.selected_items.iter().next().copied() {
                            let is_text = this
                                .workspace
                                .active_session
                                .items
                                .iter()
                                .find(|item| item.id == id)
                                .is_some_and(|item| {
                                    matches!(&item.content, ItemContent::Text { .. })
                                });

                            if is_text {
                                this.start_text_edit(id, window, cx);
                            } else {
                                this.start_rename(id, window, cx);
                            }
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
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(GAP))
                .children(rows),
        )
}
