use gpui::{Context, Entity, IntoElement, div, prelude::*, px, rgb};

use gpui_component::input::InputState;

use crate::{
    app::PeeHole,
    components::{
        item_card::{card_label, item_card},
        item_icon_mapper::{item_icon, svg_icon},
    },
    models::item::{Item, ItemContent},
};

pub fn list_card(
    item: &Item,
    selected: bool,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let icon = match &item.content {
        ItemContent::File { path } => item_icon(path),
        ItemContent::Text { .. } => svg_icon("file-text"),
    };

    let description = match &item.content {
        ItemContent::File { path } => {
            if path.is_dir() {
                "Folder".to_string()
            } else {
                let extension = path
                    .extension()
                    .map(|ext| ext.to_string_lossy().to_uppercase())
                    .unwrap_or_else(|| "File".to_string());

                extension
            }
        }

        ItemContent::Text { text } => format!("Text · {} chars", text.chars().count()),
    };

    let label = match &item.content {
        ItemContent::File { .. } => item.display_label(),

        ItemContent::Text { text } => text.split_whitespace().collect::<Vec<_>>().join(" "),
    };

    item_card(item, selected, cx)
        .w_full()
        .h(px(64.0))
        .min_w_0()
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .overflow_hidden()
        .child(
            div()
                .size(px(30.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(rgb(0x303030))
                .text_sm()
                .child(icon),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .overflow_hidden()
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(0xdddddd))
                        .child(card_label(label, rename_input)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x888888))
                        .truncate()
                        .child(description),
                ),
        )
}
