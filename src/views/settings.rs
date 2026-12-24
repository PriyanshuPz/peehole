use crate::{
    animation::ease_out,
    app::state::{Page, PeeHole},
    components::{
        item_icon_mapper::svg_icon,
        settings::{
            animation_settings::animation_settings, appearance_settings::appearance_settings,
            keyboard_settings::keyboard_settings, search_settings::search_settings,
            update_banner::update_banner, window_settings::window_settings,
        },
    },
    state::{settings::SettingsState, updates::UpdatesState},
    theme::{PeeholeTheme, colors::ThemeColors},
};

use gpui::{Animation, AnimationExt, Context, IntoElement, div, prelude::*, px};

fn settings_header(cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .w_full()
        .h(px(44.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px_3()
        .child(
            div()
                .id("back-button")
                .size(px(28.0))
                .rounded(px(7.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |style| style.bg(colors.surface_hover))
                .child(
                    svg_icon("chevron-left")
                        .size(px(18.0))
                        .text_color(colors.foreground_muted),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.current_page = Page::Home;
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_lg()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colors.foreground)
                .child("Settings"),
        )
}

fn diagnostics_row(colors: ThemeColors, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    div()
        .id("settings-diagnostics")
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap_3()
        .p_3()
        .rounded(px(10.0))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.surface_hover))
        .child(
            svg_icon("activity")
                .size(px(18.0))
                .text_color(colors.foreground_muted),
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
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(colors.foreground)
                        .child("Diagnostics"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child("Application logs and crash reports"),
                ),
        )
        .child(
            svg_icon("chevron-right")
                .size(px(16.0))
                .text_color(colors.foreground_muted),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.current_page = Page::Diagnostics;

            cx.notify();
        }))
}

fn settings_footer(colors: ThemeColors, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    div()
        .id("settings-about")
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap_3()
        .p_3()
        .rounded(px(10.0))
        .cursor_pointer()
        .hover(move |style| style.bg(colors.surface_hover))
        .child(
            svg_icon("info")
                .size(px(18.0))
                .text_color(colors.foreground_muted),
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
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(colors.foreground)
                        .child("About PeeHole"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child("Version, updates and support"),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(colors.foreground_muted)
                .child(format!("v{}", crate::version::APP_VERSION)),
        )
        .child(
            svg_icon("chevron-right")
                .size(px(16.0))
                .text_color(colors.foreground_muted),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.current_page = Page::About;
            cx.notify();
        }))
}

pub fn settings_page(
    state: &SettingsState,
    updates: &UpdatesState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(200);

    let content = div()
        .id("settings-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_1()
        .pb_3()
        .gap(px(14.0))
        .when(updates.status.available().is_some(), |element| {
            element.child(update_banner(updates, cx))
        })
        .child(appearance_settings(state, cx))
        .child(animation_settings(state, cx))
        .child(search_settings(state, cx))
        .child(window_settings(state, cx))
        .child(keyboard_settings(state, cx))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(diagnostics_row(colors, cx))
                .child(settings_footer(colors, cx)),
        );

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "settings-page-enter",
                Animation::new(duration),
                |element, progress| {
                    let progress = ease_out(progress);

                    element
                        .relative()
                        .top(px(6.0 * (1.0 - progress)))
                        .opacity(progress)
                },
            )
            .into_any_element()
    };

    div()
        .id("settings-page")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(settings_header(cx))
        .child(
            div()
                .id("settings-scroll")
                .w_full()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .child(content),
        )
}
