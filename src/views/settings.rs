use crate::app::{Page, PeeHole};

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, rgb,
};

pub fn settings_page(cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p_4()
        .gap_4()
        .child(
            div()
                .id("back-button")
                .cursor_pointer()
                .text_color(rgb(0xaaaaaa))
                .child("← Back")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.current_page = Page::Home;
                    cx.notify();
                })),
        )
        .child(div().text_xl().child("Settings"))
}
