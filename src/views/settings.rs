use crate::{
    app::{Page, PeeHole},
    models::settings::Hotkey,
};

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
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .py_2()
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().text_color(rgb(0xeeeeee)).child(title))
                .child(div().text_xs().text_color(rgb(0x888888)).child(description)),
        )
        .child(
            div()
                .w(px(36.0))
                .h(px(20.0))
                .rounded_full()
                .flex()
                .items_center()
                .px(px(3.0))
                .bg(rgb(if enabled { 0xdddddd } else { 0x444444 }))
                .when(enabled, |el| el.justify_end())
                .when(!enabled, |el| el.justify_start())
                .child(div().size(px(14.0)).rounded_full().bg(rgb(if enabled {
                    0x222222
                } else {
                    0xaaaaaa
                }))),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            on_toggle(this, window, cx);
        }))
}

fn section_title(title: &'static str) -> impl IntoElement {
    div().text_xs().text_color(rgb(0x888888)).child(title)
}

fn separator() -> impl IntoElement {
    div().w_full().h(px(1.0)).bg(rgb(0x303030))
}

pub fn settings_page(
    settings: &crate::models::settings::Settings,
    hotkey_registered: bool,
    error: Option<String>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id("settings-page")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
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
        .child(section_title("WINDOW BEHAVIOR"))
        .child(
            div()
                .flex()
                .flex_col()
                .child(toggle_row(
                    "default-pin",
                    "Always on top by default",
                    "Keep Peehole above other windows on startup.",
                    settings.default_pin,
                    |this, _, cx| {
                        this.settings_error = None;

                        this.settings.default_pin = !this.settings.default_pin;

                        this.persist_settings();
                        cx.notify();
                    },
                    cx,
                ))
                .child(separator())
                .child(toggle_row(
                    "close-to-quit",
                    "Close to quit",
                    "Exit instead of minimizing to the system tray.",
                    settings.close_to_quit,
                    |this, _, cx| {
                        this.settings_error = None;

                        this.settings.close_to_quit = !this.settings.close_to_quit;

                        this.persist_settings();
                        cx.notify();
                    },
                    cx,
                ))
                .child(separator())
                .child(toggle_row(
                    "spawn-near-cursor",
                    "Spawn near cursor",
                    "Open near your mouse pointer (coming soon).",
                    settings.spawn_near_cursor,
                    |this, _, cx| {
                        this.settings_error = None;

                        this.settings.spawn_near_cursor = !this.settings.spawn_near_cursor;

                        this.persist_settings();
                        cx.notify();
                    },
                    cx,
                )),
        )
        .child(section_title("KEYBOARD SHORTCUTS"))
        .child(toggle_row(
            "hotkey-enabled",
            "Global hotkey",
            "Show or hide Peehole from anywhere.",
            settings.hotkey_enabled,
            |this, window, cx| {
                this.toggle_hotkey(window, cx);
            },
            cx,
        ))
        .when(settings.hotkey_enabled, |el| {
            el.child(
                div()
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
                        let selected = settings.hotkey == hotkey;

                        div()
                            .id(("hotkey-option", index))
                            .w_full()
                            .p_2()
                            .rounded_md()
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_between()
                            .bg(rgb(if selected { 0x353535 } else { 0x222222 }))
                            .hover(|style| style.bg(rgb(0x404040)))
                            .text_sm()
                            .text_color(rgb(0xdddddd))
                            .child(hotkey.label())
                            .when(selected, |el| el.child("✓"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.change_hotkey(hotkey, window, cx);
                            }))
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if hotkey_registered {
                                0x77bb88
                            } else {
                                0xdd7777
                            }))
                            .child(if hotkey_registered {
                                "Shortcut registered"
                            } else {
                                "Shortcut not registered"
                            }),
                    ),
            )
        })
        .when_some(error, |el, error| {
            el.child(
                div()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(0x351b1b))
                    .text_xs()
                    .text_color(rgb(0xee9999))
                    .child(error),
            )
        })
        .child(separator())
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(rgb(0x777777))
                .child("Peehole")
                .child(concat!("v", env!("CARGO_PKG_VERSION"))),
        )
}
