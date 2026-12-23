use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px, rgb,
};

use crate::{
    app::state::PeeHole,
    components::{
        item_icon_mapper::svg_icon, section::section, separator::separator,
        settings::toggle_row::toggle_row,
    },
    models::appearance::{AccentColor, AppTheme},
    platform::appearance::system_accent_color,
    state::settings::SettingsState,
    theme::PeeholeTheme,
};

const ROW_PADDING: f32 = 10.0;

const CUSTOM_ACCENTS: &[u32] = &[
    0x6366f1, // Indigo
    0xa855f7, // Purple
    0xec4899, // Pink
    0xef4444, // Red
    0xf59e0b, // Amber
    0x22c55e, // Green
    0x14b8a6, // Teal
];

fn accent_option(
    index: usize,
    accent: AccentColor,
    selected: bool,
    color: u32,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let is_system = accent == AccentColor::System;

    // Choose a readable foreground for each swatch.
    let r = ((color >> 16) & 0xff) as f32;
    let g = ((color >> 8) & 0xff) as f32;
    let b = (color & 0xff) as f32;

    let brightness = r * 0.299 + g * 0.587 + b * 0.114;

    let foreground = rgb(if brightness > 160.0 {
        0x111111
    } else {
        0xffffff
    });

    div()
        .id(("accent-option", index))
        .size(px(26.0))
        .flex_shrink_0()
        .rounded_full()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(if selected {
            colors.foreground
        } else {
            colors.border
        })
        .bg(rgb(color))
        .hover(move |style| style.border_color(colors.foreground))
        .when(selected || is_system, |el| {
            el.child(
                svg_icon(if selected { "check" } else { "monitor" })
                    .size(px(13.0))
                    .text_color(foreground),
            )
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.set_accent(accent, window, cx);
            cx.notify();
        }))
}

fn theme_option(
    theme: AppTheme,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let (background, surface, foreground) = match theme {
        AppTheme::System => (0x777777, 0x999999, 0xeeeeee),
        AppTheme::Light => (0xf0f0f0, 0xffffff, 0x555555),
        AppTheme::Dark => (0x191919, 0x303030, 0xdddddd),
        AppTheme::Midnight => (0x10131c, 0x293246, 0xa5afc7),
        AppTheme::Oled => (0x000000, 0x202020, 0xdddddd),
    };

    div()
        .id(format!("theme-option-{}", theme.label()))
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(5.0))
        .cursor_pointer()
        .child(
            div()
                .w_full()
                .h(px(42.0))
                .relative()
                .rounded(px(7.0))
                .overflow_hidden()
                .bg(rgb(background))
                .border_1()
                .border_color(if selected {
                    colors.accent
                } else {
                    colors.border_hover
                })
                .p(px(5.0))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(div().w_full().h(px(4.0)).rounded_full().bg(rgb(foreground)))
                .child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .gap(px(3.0))
                        .children((0..2).map(|_| div().flex_1().rounded(px(3.0)).bg(rgb(surface)))),
                )
                .when(selected, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom(px(3.0))
                            .right(px(3.0))
                            .size(px(14.0))
                            .rounded_full()
                            .bg(colors.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                svg_icon("check")
                                    .size(px(10.0))
                                    .text_color(colors.accent_foreground),
                            ),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(if selected {
                    colors.accent
                } else {
                    colors.foreground_muted
                })
                .child(theme.label()),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.set_theme(theme, window, cx);
            cx.notify();
        }))
}

pub fn appearance_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let appearance = &state.settings.appearance;

    let system_accent = system_accent_color();

    section(
        "APPEARANCE",
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(ROW_PADDING))
            .child(div().text_sm().text_color(colors.foreground).child("Theme"))
            .child(
                div().w_full().flex().gap(px(5.0)).children(
                    AppTheme::ALL
                        .into_iter()
                        .map(|theme| theme_option(theme, appearance.theme == theme, cx)),
                ),
            )
            .child(separator(colors))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(colors.foreground)
                            .child("Accent colour"),
                    )
                    .child(div().text_xs().text_color(colors.foreground_subtle).child(
                        match appearance.accent {
                            AccentColor::System => "System",
                            AccentColor::Custom(_) => "Custom",
                        },
                    )),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(accent_option(
                        0,
                        AccentColor::System,
                        appearance.accent == AccentColor::System,
                        system_accent,
                        cx,
                    ))
                    .children(
                        CUSTOM_ACCENTS
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, color)| {
                                let accent = AccentColor::Custom(color);

                                accent_option(
                                    index + 1,
                                    accent,
                                    appearance.accent == accent,
                                    color,
                                    cx,
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(colors.foreground_subtle)
                    .child("System uses your Windows accent colour."),
            )
            .child(toggle_row(
                "disable-easter-eggs",
                "Disable Easter eggs",
                "Hide seasonal decorations and other hidden effects.",
                state.settings.disable_easter_eggs,
                |this, window, cx| {
                    this.toggle_easter_eggs(window, cx);
                },
                cx,
            )),
        colors,
    )
}
