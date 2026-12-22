use gpui::{Context, IntoElement, div, prelude::*, px};

use crate::{
    app::state::{Page, PeeHole},
    components::item_icon_mapper::svg_icon,
    theme::PeeholeTheme,
    updater::state::UpdateState,
};

pub fn update_banner(status: &UpdateState, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let UpdateState::Available(update) = status else {
        return div().into_any_element();
    };

    div()
        .id("update-banner")
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap_3()
        .p_3()
        .rounded(px(10.0))
        .border_1()
        .border_color(colors.accent.opacity(0.25))
        .bg(colors.accent.opacity(0.08))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.accent.opacity(0.14)))
        .child(
            div()
                .size(px(34.0))
                .flex_shrink_0()
                .rounded(px(8.0))
                .bg(colors.accent.opacity(0.12))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg_icon("arrow-up-circle")
                        .size(px(19.0))
                        .text_color(colors.accent),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(colors.foreground)
                        .child("Update available"),
                )
                .child(
                    div()
                        .text_xs()
                        .whitespace_normal()
                        .text_color(colors.foreground_muted)
                        .child(format!("PeeHole v{} is now available.", update.version)),
                ),
        )
        .child(
            svg_icon("chevron-right")
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(colors.foreground_muted),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.current_page = Page::About;
            cx.notify();
        }))
        .into_any_element()
}
