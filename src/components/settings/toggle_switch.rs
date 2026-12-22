use gpui::{IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px, rgb};

use crate::theme::colors::ThemeColors;

pub fn toggle_switch(enabled: bool, colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .w(px(36.0))
        .h(px(20.0))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .px(px(3.0))
        .bg(if enabled {
            colors.accent
        } else {
            colors.foreground_subtle.opacity(0.35)
        })
        .when(enabled, |el| el.justify_end())
        .when(!enabled, |el| el.justify_start())
        .child(
            div()
                .size(px(14.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(0xffffff))
                .shadow_sm(),
        )
}
