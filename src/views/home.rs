use std::collections::HashSet;

use gpui::{Context, Entity, FocusHandle, IntoElement, Window, div, prelude::*, rgb, rgba};
use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{app::PeeHole, components::item_view::items_view, models::workspace::Workspace};

pub fn home_page(
    workspace: &Workspace,
    selected_items: &HashSet<Uuid>,
    focus: &FocusHandle,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    window: &mut Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    div()
        .id("home-drop-zone")
        .track_focus(focus)
        .size_full()
        .flex()
        .flex_col()
        .p_3()
        .on_click(cx.listener(|this, _, window, cx| {
            this.grid_focus.focus(window, cx);
        }))
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
            if this.rename_input.is_some() {
                return;
            }

            if event.keystroke.key == "v" && event.keystroke.modifiers.control {
                if let Some(clipboard) = cx.read_from_clipboard() {
                    if let Some(text) = clipboard.text() {
                        this.add_text(text.to_string());
                        cx.stop_propagation();
                        cx.notify();
                    }
                }
            }
        }))
        .child(if workspace.active_session.items.is_empty() {
            empty_view().into_any_element()
        } else {
            items_view(
                &workspace.active_session.items,
                focus,
                selected_items,
                renaming_item,
                rename_input,
                window,
                cx,
            )
            .into_any_element()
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
                .child("Drop anything here"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x888888))
                .child("Drag files or folders, or paste text"),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x666666))
                .child("Ctrl + V to paste"),
        )
}
