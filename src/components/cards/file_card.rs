use std::path::Path;

use gpui::{Context, div, prelude::*, px};

use crate::{
    app::state::PeeHole, components::item_card::item_card, models::item::Item, theme::PeeholeTheme,
};

pub fn file_card(
    item: &Item,
    path: &Path,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let kind = item.kind();
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let is_dark = theme.is_dark();

    let preview = item.thumbnail(colors, is_dark);
    let size = file_size(path);

    item_card(item, selected, cx)
        .p(px(10.0))
        .gap(px(6.0))
        // File metadata
        .child(
            div()
                .w_full()
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(colors.foreground_muted)
                        .child(format!("{:?}", kind)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child(size),
                ),
        )
        // Thumbnail or file icon
        .child(
            div()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .overflow_hidden()
                .child(preview),
        )
}

fn file_size(path: &Path) -> String {
    if path.is_dir() {
        return "Directory".to_owned();
    }

    let Ok(metadata) = path.metadata() else {
        return "Unavailable".to_owned();
    };

    let bytes = metadata.len() as f64;

    match bytes {
        b if b >= 1_073_741_824.0 => {
            format!("{:.1} GB", b / 1_073_741_824.0)
        }

        b if b >= 1_048_576.0 => {
            format!("{:.1} MB", b / 1_048_576.0)
        }

        b if b >= 1024.0 => {
            format!("{:.1} KB", b / 1024.0)
        }

        b => format!("{} B", b as u64),
    }
}
