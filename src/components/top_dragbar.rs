use crate::app::state::{Page, PeeHole};
use crate::platform::window::{hide_window, start_window_drag, toggle_window_pin};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb, rgba, svg,
};

pub fn drag_bar(is_pinned: bool, cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .id("drag-bar")
        .w_full()
        .h(px(32.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(rgba(0x20202066))
        .px_2()
        .child(
            div()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                    start_window_drag(window);
                })
                .child(
                    div()
                        .w(px(36.0))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(rgb(0x555555)),
                ),
        )
        .child(
            div()
                .id("settings-button")
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .text_color(rgb(0xaaaaaa))
                .hover(|style| style.bg(rgb(0x353535)))
                .child(
                    svg()
                        .path("icons/settings.svg")
                        .size(px(16.0))
                        .text_color(rgb(0xaaaaaa)),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.current_page == Page::Home {
                        this.current_page = Page::Settings;
                    } else {
                        this.current_page = Page::Home;
                    }
                    cx.notify();
                })),
        )
        .child(
            div()
                .id("pin-button")
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .text_color(rgb(0xaaaaaa))
                .child(if is_pinned {
                    svg()
                        .path("icons/pin-off.svg")
                        .size(px(16.0))
                        .text_color(rgb(0xaaaaaa))
                } else {
                    svg()
                        .path("icons/pin.svg")
                        .size(px(16.0))
                        .text_color(rgb(0xaaaaaa))
                })
                .bg(rgb(if is_pinned { 0x353535 } else { 0x202020 }))
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(pinned) = toggle_window_pin(window) {
                        this.settings.is_pinned_top = pinned;
                        cx.notify();
                    }
                })),
        )
        .child(
            div()
                .id("min-button")
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .text_color(rgb(0xaaaaaa))
                .child(
                    svg()
                        .path("icons/x.svg")
                        .size(px(16.0))
                        .text_color(rgb(0xaaaaaa)),
                )
                .bg(rgb(0x202020))
                .on_click(cx.listener(|this, _, window, _| {
                    if this.settings.settings.close_to_quit || !this.settings.tray_available {
                        window.remove_window();
                    } else {
                        hide_window(window);
                    }
                })),
        )
}
