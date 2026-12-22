use crate::theme::colors::ThemeColors;
use gpui::{IntoElement, Styled, div, px};

pub fn separator(colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w_full()
        .h(px(1.0))
        .flex_shrink_0()
        .bg(colors.border.opacity(0.65))
}
