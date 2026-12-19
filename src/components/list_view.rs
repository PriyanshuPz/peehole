use std::collections::HashSet;

use gpui::{Context, Entity, IntoElement, div, prelude::*, px};

use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{app::state::PeeHole, components::list_card::list_card, models::item::Item};

pub fn list_view(
    items: &[&Item],
    selected_items: &HashSet<Uuid>,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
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
            let input = if renaming_item == Some(item.id) {
                rename_input
            } else {
                None
            };

            div().w_full().min_w_0().flex_shrink_0().child(list_card(
                item,
                selected_items.contains(&item.id),
                input,
                cx,
            ))
        }))
}
