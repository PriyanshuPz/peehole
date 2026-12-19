use gpui::{Context, Entity, IntoElement, div, prelude::*, px};

use gpui_component::input::InputState;

use crate::{
    app::state::PeeHole,
    components::item_card::{card_label, item_card},
    models::{
        item::{Item, ItemContent},
        item_kind::ItemKind,
    },
    theme::PeeholeTheme,
};

pub fn list_card(
    item: &Item,
    selected: bool,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let description = match &item.content {
        ItemContent::File { path } => {
            if path.is_dir() {
                "Folder".to_string()
            } else {
                path.extension()
                    .map(|ext| ext.to_string_lossy().to_uppercase())
                    .unwrap_or_else(|| "File".to_string())
            }
        }

        ItemContent::Text { text } => {
            format!("Text · {} chars", text.chars().count())
        }
    };

    let label = match &item.content {
        ItemContent::File { .. } => item.display_label(),

        ItemContent::Text { text } => text.split_whitespace().collect::<Vec<_>>().join(" "),
    };

    let is_file = item.kind() != ItemKind::Text;

    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let is_dark = theme.is_dark();

    let preview = item.thumbnail(colors, is_dark);

    item_card(item, selected, cx)
        .w_full()
        .h(px(54.0))
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .px(px(10.0))
        .py(px(6.0))
        // File thumbnail
        .when(is_file, |row| {
            row.child(
                div()
                    .size(px(34.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(7.0))
                    .overflow_hidden()
                    .bg(colors.background.opacity(0.5))
                    .child(preview),
            )
        })
        // Item information
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.0))
                .overflow_hidden()
                // Filename or text preview
                .child(card_label(label, rename_input, colors))
                // Secondary information
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_xs()
                        .truncate()
                        .text_color(colors.foreground_subtle)
                        .child(description),
                ),
        )
}
