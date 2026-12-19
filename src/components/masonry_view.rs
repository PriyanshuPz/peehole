use std::collections::HashSet;

use gpui::{AnyElement, Context, Entity, IntoElement, ParentElement, Styled, div, px};
use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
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
            .flex_shrink_0()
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
pub fn masonry_view(
    layout: GridLayout,
    items: &Vec<&Item>,
    selected_items: &HashSet<Uuid>,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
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
                        .child(card_label(item.display_label(), item_rename_input)),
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
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .gap(px(GAP))
        .children(rows)
}
