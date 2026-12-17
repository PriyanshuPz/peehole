use std::{fs, process::Command};

use gpui::{ClipboardItem, Context, div, prelude::*, rgb};

use crate::{
    app::PeeHole,
    components::{cards::card_size::text_card_size, item_card::item_card},
    models::item::Item,
};

pub fn text_card(
    item: &Item,
    text: &str,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let count = text.chars().count();
    let (_, _, limit) = text_card_size(count);

    let mut preview: String = text.chars().take(limit).collect();

    if count > limit {
        preview.push('…');
    }

    let full_text = text.to_owned();
    let id = item.id;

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
        .on_click(cx.listener(move |_, event: &gpui::ClickEvent, _, cx| {
            cx.stop_propagation();

            if event.click_count() == 2 {
                let path = std::env::temp_dir().join(format!("peehole-{id}.txt"));

                match fs::write(&path, &full_text) {
                    Ok(_) => {
                        if let Err(err) = Command::new("notepad.exe").arg(&path).spawn() {
                            eprintln!("Failed to open Notepad: {err}");
                        }
                    }
                    Err(err) => {
                        eprintln!("Failed to write text: {err}");
                    }
                }
            } else if event.click_count() == 1 {
                cx.write_to_clipboard(ClipboardItem::new_string(full_text.clone()));
            }
        }))
}
