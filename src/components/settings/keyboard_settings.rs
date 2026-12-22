use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};

use crate::{
    app::state::PeeHole,
    components::{
        item_icon_mapper::svg_icon, section::section, separator::separator,
        settings::toggle_row::toggle_row,
    },
    models::settings::Hotkey,
    state::settings::SettingsState,
    theme::PeeholeTheme,
};
const ROW_PADDING: f32 = 10.0;

fn hotkey_option(
    hotkey: Hotkey,
    index: usize,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let keys: &[&str] = match hotkey {
        Hotkey::CtrlShiftSpace => &["Ctrl", "Shift", "Space"],
        Hotkey::CtrlAltSpace => &["Ctrl", "Alt", "Space"],
        Hotkey::CtrlAltP => &["Ctrl", "Alt", "P"],
    };

    div()
        .id(("hotkey-option", index))
        .w_full()
        .min_w_0()
        .h(px(34.0))
        .px_2()
        .rounded(px(7.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(4.0))
        .border_1()
        .border_color(if selected {
            colors.accent.opacity(0.5)
        } else {
            colors.border
        })
        .bg(if selected {
            colors.selection
        } else {
            colors.background.opacity(0.5)
        })
        .hover(move |style| style.bg(colors.surface_hover))
        .children(keys.iter().copied().map(|key| {
            div()
                .h(px(21.0))
                .min_w(px(20.0))
                .px(px(5.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(colors.border_hover)
                .bg(colors.surface_active)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(colors.foreground)
                .child(key)
        }))
        .child(div().flex_1())
        .when(selected, |el| {
            el.child(svg_icon("check").size(px(14.0)).text_color(colors.accent))
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.change_hotkey(hotkey, window);
            cx.notify();
        }))
}

pub fn keyboard_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;
    let settings = &state.settings;

    let registered = state.hotkey_registered;

    let status_color = if registered {
        colors.success
    } else {
        colors.danger
    };

    section(
        "KEYBOARD",
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(toggle_row(
                "hotkey-enabled",
                "Global hotkey",
                "Show or hide Peehole from anywhere.",
                settings.hotkey_enabled,
                |this, window, _| {
                    this.settings.toggle_hotkey(window);
                },
                cx,
            ))
            .when(settings.hotkey_enabled, |el| {
                el.child(separator(colors)).child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .p(px(ROW_PADDING))
                        .child(
                            div()
                                .text_sm()
                                .text_color(colors.foreground)
                                .child("Toggle Peehole"),
                        )
                        .children(Hotkey::ALL.into_iter().enumerate().map(|(index, hotkey)| {
                            hotkey_option(hotkey, index, settings.hotkey == hotkey, cx)
                        }))
                        .child(
                            div()
                                .mt_1()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(div().size(px(6.0)).rounded_full().bg(status_color))
                                .child(div().text_xs().text_color(status_color).child(
                                    if registered {
                                        "Shortcut registered"
                                    } else {
                                        "Shortcut not registered"
                                    },
                                )),
                        ),
                )
            }),
        colors,
    )
}
