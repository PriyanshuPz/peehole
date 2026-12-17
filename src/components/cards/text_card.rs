use gpui::{Context, div, prelude::*, rgb};

use crate::{app::PeeHole, components::item_card::item_card, models::item::Item};

pub fn text_card(
    item: &Item,
    text: &str,
    selected: bool,
    preview_limit: usize,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let count = text.chars().count();

    let mut preview: String = text.chars().take(preview_limit).collect();

    if count > preview_limit {
        preview.push('…');
    }

    item_card(item, selected, cx)
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .items_start()
        .justify_between()
        .overflow_hidden()
        .p_2()
        .gap_1()
        .cursor_pointer()
        .child(
            div()
                .w_full()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .text_sm()
                .text_left()
                .text_color(rgb(0xdddddd))
                .child(preview),
        )
        .child(
            div()
                .w_full()
                .flex_shrink_0()
                .text_xs()
                .text_color(rgb(0x777777))
                .child(format!("{count} chars")),
        )
}
