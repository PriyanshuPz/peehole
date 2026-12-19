use gpui::{Context, div, prelude::*, px};

use crate::{
    app::state::PeeHole, components::item_card::item_card, models::item::Item, theme::PeeholeTheme,
};

pub fn text_card(
    item: &Item,
    text: &str,
    selected: bool,
    preview_limit: usize,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let colors = PeeholeTheme::global(cx).colors;

    let count = text.chars().count();

    let mut preview: String = text.chars().take(preview_limit).collect();

    if count > preview_limit {
        preview.push('…');
    }

    item_card(item, selected, cx)
        .items_start()
        .p(px(10.0))
        .gap(px(4.0))
        // Text preview
        .child(
            div()
                .w_full()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .text_sm()
                .text_left()
                .line_height(px(19.0))
                .text_color(colors.foreground)
                .child(preview),
        )
        // Character count
        .child(
            div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_end()
                .text_xs()
                .text_color(colors.foreground_subtle)
                .child(format!("{count} chars")),
        )
}
