use std::collections::HashSet;

use gpui::{Context, IntoElement, div, prelude::*, px};

use uuid::Uuid;

use crate::{
    app::state::PeeHole, components::list_card::list_card, models::item::Item,
    state::editor::EditorState,
};

const LIST_GAP: f32 = 4.0;

pub fn list_view(
    items: &[&Item],
    selected_items: &HashSet<Uuid>,
    editor: &EditorState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    div()
        .id("list-view")
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(LIST_GAP))
        .children(items.iter().map(|item| {
            list_card(
                item,
                selected_items.contains(&item.id),
                editor.rename_input_for(item.id),
                cx,
            )
        }))
}
