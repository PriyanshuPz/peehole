use gpui::{IntoElement, div, prelude::*, rgb};

pub fn text_card(text: &str) -> impl IntoElement + use<> {
    let count = text.chars().count();

    let preview: String = text.chars().take(240).collect();

    let preview = if count > 240 {
        format!("{preview}…")
    } else {
        preview
    };

    div().size_full().overflow_hidden().child(
        div()
            .overflow_hidden()
            .text_sm()
            .text_color(rgb(0xdddddd))
            .child(preview),
    )
}
