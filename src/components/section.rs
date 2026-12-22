use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::theme::colors::ThemeColors;

const PANEL_RADIUS: f32 = 12.0;

pub fn section(
    title: &'static str,
    content: impl IntoElement,
    colors: ThemeColors,
) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .px_1()
                .text_xs()
                .text_color(colors.foreground_subtle)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .rounded(px(PANEL_RADIUS))
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .overflow_hidden()
                .child(content),
        )
}
