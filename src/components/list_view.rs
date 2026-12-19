use std::collections::HashSet;

use gpui::{Context, IntoElement, div, prelude::*, px};

use uuid::Uuid;

use crate::{
    app::state::PeeHole, components::list_card::list_card, models::item::Item,
    state::editor::EditorState,
};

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
        .gap(px(6.0))
        .children(items.iter().map(|item| {
            let input = editor.rename_input_for(item.id);

            div().w_full().min_w_0().flex_shrink_0().child(list_card(
                item,
                selected_items.contains(&item.id),
                input,
                cx,
            ))
        }))
}
