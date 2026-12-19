use crate::app::state::{Page, PeeHole};
use crate::models::settings::Hotkey;
use crate::state::settings::{SettingToggle, SettingsState};

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px, rgb,
};

fn toggle_row(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    enabled: bool,
    on_toggle: impl Fn(&mut PeeHole, &mut Window, &mut Context<PeeHole>) + 'static,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id(id)
        .w_full()
        .min_w_0()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap_3()
        .py_3()
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .whitespace_normal()
                        .text_sm()
                        .text_color(rgb(0xeeeeee))
                        .child(title),
                )
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .whitespace_normal()
                        .text_xs()
                        .text_color(rgb(0x888888))
                        .child(description),
                ),
        )
        .child(
            div()
                .w(px(36.0))
                .h(px(20.0))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .px(px(3.0))
                .bg(rgb(if enabled { 0xdddddd } else { 0x444444 }))
                .when(enabled, |el| el.justify_end())
                .when(!enabled, |el| el.justify_start())
                .child(
                    div()
                        .size(px(14.0))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(if enabled { 0x222222 } else { 0xaaaaaa })),
                ),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            on_toggle(this, window, cx);
        }))
}

fn separator() -> impl IntoElement {
    div().w_full().h(px(1.0)).flex_shrink_0().bg(rgb(0x303030))
}

struct ToggleDefinition {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    setting: SettingToggle,
}

const WINDOW_SETTINGS: &[ToggleDefinition] = &[
    ToggleDefinition {
        id: "default-pin",
        title: "Always on top by default",
        description: "Keep Peehole above other windows on startup.",
        setting: SettingToggle::DefaultPin,
    },
    ToggleDefinition {
        id: "close-to-quit",
        title: "Close to quit",
        description: "Exit instead of minimizing to the system tray.",
        setting: SettingToggle::CloseToQuit,
    },
    ToggleDefinition {
        id: "spawn-near-cursor",
        title: "Spawn near cursor",
        description: "Open near your mouse pointer.",
        setting: SettingToggle::SpawnNearCursor,
    },
    ToggleDefinition {
        id: "spawn-compact",
        title: "Spawn in compact mode",
        description: "Open in a smaller window with a compact list layout.",
        setting: SettingToggle::SpawnCompact,
    },
];

pub fn settings_page(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .id("settings-page")
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .p_4()
                .gap_4()
                .child(
                    div()
                        .id("back-button")
                        .cursor_pointer()
                        .text_sm()
                        .text_color(rgb(0xaaaaaa))
                        .child("← Back")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.current_page = Page::Home;
                            cx.notify();
                        })),
                )
                .child(div().text_xl().text_color(rgb(0xeeeeee)).child("Settings"))
                .child(window_settings(state, cx))
                .child(keyboard_settings(state, cx))
                .when_some(state.settings_error.clone(), |el, error| {
                    el.child(settings_error(error))
                })
                .child(separator())
                .child(settings_footer()),
        )
}

fn window_settings(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .children(
            WINDOW_SETTINGS
                .iter()
                .enumerate()
                .map(|(index, definition)| {
                    let setting = definition.setting;

                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .when(index > 0, |el| el.child(separator()))
                        .child(toggle_row(
                            definition.id,
                            definition.title,
                            definition.description,
                            state.is_enabled(setting),
                            move |this, _, cx| {
                                this.settings.toggle(setting);
                                cx.notify();
                            },
                            cx,
                        ))
                }),
        )
}

fn hotkey_option(
    hotkey: Hotkey,
    index: usize,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    div()
        .id(("hotkey-option", index))
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .p_2()
        .rounded_md()
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .bg(rgb(if selected { 0x353535 } else { 0x222222 }))
        .hover(|style| style.bg(rgb(0x404040)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .text_sm()
                .text_color(rgb(0xdddddd))
                .child(hotkey.label()),
        )
        .when(selected, |el| {
            el.child(div().flex_shrink_0().text_color(rgb(0xdddddd)).child("✓"))
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.settings.change_hotkey(hotkey, window);
            cx.notify();
        }))
}

fn keyboard_settings(state: &SettingsState, cx: &mut Context<PeeHole>) -> impl IntoElement {
    let settings = &state.settings;
    let registered = state.hotkey_registered;

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .child(toggle_row(
            "hotkey-enabled",
            "Global hotkey",
            "Show or hide Peehole from anywhere.",
            settings.hotkey_enabled,
            |this, window, cx| {
                this.settings.toggle_hotkey(window);
                cx.notify();
            },
            cx,
        ))
        .when(settings.hotkey_enabled, |el| {
            el.child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xaaaaaa))
                            .child("Toggle Peehole"),
                    )
                    .children(Hotkey::ALL.into_iter().enumerate().map(|(index, hotkey)| {
                        hotkey_option(hotkey, index, settings.hotkey == hotkey, cx)
                    }))
                    .child(
                        div()
                            .w_full()
                            .whitespace_normal()
                            .text_xs()
                            .text_color(rgb(if registered { 0x77bb88 } else { 0xdd7777 }))
                            .child(if registered {
                                "Shortcut registered"
                            } else {
                                "Shortcut not registered"
                            }),
                    ),
            )
        })
}

fn settings_error(error: String) -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .whitespace_normal()
        .p_2()
        .rounded_md()
        .bg(rgb(0x351b1b))
        .text_xs()
        .text_color(rgb(0xee9999))
        .child(error)
}

fn settings_footer() -> impl IntoElement {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .text_xs()
        .text_color(rgb(0x777777))
        .child(crate::version::APP_NAME)
        .child(format!("v{}", crate::version::APP_VERSION))
}
