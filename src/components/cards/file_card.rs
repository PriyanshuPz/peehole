use std::path::Path;

use gpui::{Context, Entity, IntoElement, MouseButton, div, prelude::*, px, rgb, svg};

use gpui_component::input::InputState;

use crate::{
    app::PeeHole,
    components::{
        item_card::{card_label, item_card},
        item_icon_mapper::item_icon,
    },
    models::item::Item,
    platform::drag_n_drop::drag_files,
};

pub fn file_card(
    item: &Item,
    path: &Path,
    selected: bool,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let id = item.id;

    let kind = if path.is_dir() {
        "Folder".to_owned()
    } else {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_uppercase())
            .unwrap_or_else(|| "File".to_owned())
    };

    let size = file_size(path);

    item_card(item, selected, cx)
        .w(px(156.0))
        .h(px(156.0))
        .p_3()
        .gap_2()
        // Header
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_xs().text_color(rgb(0x888888)).child(kind))
                .child(
                    div()
                        .id("native-drag")
                        .size(px(20.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(
                            svg()
                                .path("icons/external-link.svg")
                                .size(px(12.0))
                                .text_color(rgb(0x888888)),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();

                                let paths = this.get_drag_paths(id);

                                if paths.is_empty() {
                                    return;
                                }

                                cx.defer(move |_| {
                                    if let Err(err) = drag_files(&paths) {
                                        eprintln!("Drag failed: {err}");
                                    }
                                });
                            }),
                        ),
                ),
        )
        // File preview
        .child(
            div()
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(item_icon(path)),
        )
        // Footer
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(card_label(item, rename_input, cx))
                .child(div().text_xs().text_color(rgb(0x777777)).child(size)),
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
