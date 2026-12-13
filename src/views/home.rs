use std::path::PathBuf;

use gpui::{Context, ExternalPaths, IntoElement, Window, div, prelude::*, px, rgb, rgba};

use crate::app::PeeHole;

pub fn home_page(
    items: &[PathBuf],
    _window: &mut Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id("home-drop-zone")
        .size_full()
        .flex()
        .flex_col()
        .p_3()
        .drag_over(|style, _: &ExternalPaths, _, _| style.bg(rgba(0x2563EB20)))
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            for path in paths.paths() {
                if !this.items.contains(path) {
                    this.items.push(path.clone());
                }
            }

            cx.notify();
        }))
        .child(if items.is_empty() {
            empty_view().into_any_element()
        } else {
            items_view(items).into_any_element()
        })
}

fn empty_view() -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .border_1()
        .border_dashed()
        .border_color(rgba(0xFFFFFF25))
        .rounded_lg()
        .child(
            div()
                .text_lg()
                .text_color(rgb(0xdddddd))
                .child("Drop files here"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x888888))
                .child("Drag files or folders into Peehole"),
        )
}

fn items_view(items: &[PathBuf]) -> impl IntoElement {
    div()
        .id("items-list")
        .size_full()
        .flex()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .children(items.iter().map(|path| {
            let name = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned();

            div()
                .w_full()
                .h(px(48.0))
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .rounded_md()
                .bg(rgba(0xFFFFFF08))
                .child("📄")
                .child(div().text_sm().text_color(rgb(0xdddddd)).child(name))
        }))
}
