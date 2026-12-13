use gpui::{ClipboardItem, Context, Entity, IntoElement, div, prelude::*, px, rgb, rgba, svg};

use gpui_component::input::InputState;

use crate::{
    app::PeeHole,
    components::item_card::{card_label, item_card},
    models::item::Item,
};

pub fn text_card(
    item: &Item,
    text: &str,
    selected: bool,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let count = text.chars().count();

    let (width, height, limit) = match count {
        0..=80 => (156.0, 156.0, 80),
        81..=240 => (320.0, 156.0, 240),
        _ => (320.0, 240.0, 420),
    };

    let preview: String = text.chars().take(limit).collect();

    let preview = if count > limit {
        format!("{preview}…")
    } else {
        preview
    };

    let clipboard_text = text.to_owned();

    item_card(item, selected, cx)
        .w(px(width))
        .h(px(height))
        .p_3()
        .gap_3()
        // Header
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    svg()
                        .path("icons/file-text.svg")
                        .size(px(12.0))
                        .text_color(rgb(0x999999)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(card_label(item, rename_input, cx)),
                )
                .child(
                    div()
                        .id("copy-text")
                        .size(px(22.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|style| style.bg(rgba(0xFFFFFF15)))
                        .child(
                            svg()
                                .path("icons/copy.svg")
                                .size(px(14.0))
                                .text_color(rgb(0x999999)),
                        )
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();

                            cx.write_to_clipboard(ClipboardItem::new_string(
                                clipboard_text.clone(),
                            ));
                        }),
                ),
        )
        // Text preview
        .child(
            div()
                .flex_1()
                .w_full()
                .overflow_hidden()
                .text_sm()
                .text_color(rgb(0xdddddd))
                .child(preview),
        )
        // Footer
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .bg(rgba(0xFFFFFF08))
                        .text_xs()
                        .text_color(rgb(0x999999))
                        .child("Text"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x777777))
                        .child(format!("{count} chars")),
                ),
        )
}
