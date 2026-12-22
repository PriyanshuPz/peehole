use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::theme::colors::ThemeColors;

pub fn setting_label(
    title: &'static str,
    description: &'static str,
    colors: ThemeColors,
) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .w_full()
                .text_sm()
                .whitespace_normal()
                .text_color(colors.foreground)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .text_xs()
                .whitespace_normal()
                .text_color(colors.foreground_muted)
                .child(description),
        )
}
