use std::collections::HashSet;

use gpui::{
    Context, Entity, FocusHandle, IntoElement, MouseButton, Window, div, prelude::*, rgb, rgba,
};

use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    components::{item_view::items_view, search_bar::search_bar},
    models::{item::Item, search::SearchState, workspace::Workspace},
    platform::drag_n_drop::DropContent,
};

pub fn home_page(
    workspace: &Workspace,
    selected_items: &HashSet<Uuid>,
    focus: &FocusHandle,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    search: &SearchState,
    search_input: Option<&Entity<InputState>>,
    window: &mut Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let mut visible_items: Vec<&Item> = workspace
        .active_session
        .items
        .iter()
        .filter(|item| search.matches(item))
        .collect();

    visible_items.sort_by(|a, b| b.added_at.cmp(&a.added_at));

    let visible_count = visible_items.len();
    let is_workspace_empty = workspace.active_session.items.is_empty();
    let is_search_empty = visible_items.is_empty() && !is_workspace_empty;

    div()
        .id("home-drop-zone")
        .w_full()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .when_some(search_input, |container, input| {
            container.child(search_bar(input, search, visible_count, cx))
        })
        .child(
            div()
                .id("content")
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .child(if is_workspace_empty {
                    empty_view(focus, cx).into_any_element()
                } else if is_search_empty {
                    no_results_view(focus, cx).into_any_element()
                } else {
                    items_view(
                        &visible_items,
                        focus,
                        selected_items,
                        renaming_item,
                        rename_input,
                        window,
                        cx,
                    )
                    .into_any_element()
                }),
        )
}

fn empty_view(focus: &FocusHandle, cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .id("empty-workspace")
        .track_focus(focus)
        .size_full()
        .min_h_0()
        .p_3()
        .on_click(cx.listener(|this, _, window, cx| {
            this.selection.focus.focus(window, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                this.open_workspace_context_menu(event.position, window, cx);
            }),
        )
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if this.context_menu.is_some() {
                if event.keystroke.key == "escape" {
                    this.close_context_menu(cx);
                }

                cx.stop_propagation();
                return;
            }

            if event.keystroke.modifiers.control {
                match event.keystroke.key.as_str() {
                    "v" => {
                        if let Some(clipboard) = cx.read_from_clipboard() {
                            if let Some(text) = clipboard.text() {
                                this.handle_drop(DropContent::Text(text.to_string()), cx);
                                cx.notify();
                            }
                        }

                        cx.stop_propagation();
                    }

                    "f" => {
                        this.focus_search(window, cx);
                        cx.stop_propagation();
                    }

                    _ => {}
                }
            }
        }))
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .border_1()
                .border_dashed()
                .border_color(rgba(0xffffff25))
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
                ),
        )
}

fn no_results_view(focus: &FocusHandle, cx: &mut Context<PeeHole>) -> impl IntoElement {
    div()
        .id("no-search-results")
        .track_focus(focus)
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_3()
        .on_click(cx.listener(|this, _, window, cx| {
            this.selection.focus.focus(window, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                this.open_workspace_context_menu(event.position, window, cx);
            }),
        )
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if this.context_menu.is_some() {
                if event.keystroke.key == "escape" {
                    this.close_context_menu(cx);
                }

                cx.stop_propagation();
                return;
            }

            if event.keystroke.key == "escape" {
                this.clear_search(window, cx);
                cx.stop_propagation();
            }

            if event.keystroke.modifiers.control {
                match event.keystroke.key.as_str() {
                    "f" => {
                        this.focus_search(window, cx);
                        cx.stop_propagation();
                    }

                    "v" => {
                        if let Some(clipboard) = cx.read_from_clipboard() {
                            if let Some(text) = clipboard.text() {
                                this.handle_drop(DropContent::Text(text.to_string()), cx);
                                cx.notify();
                            }
                        }

                        cx.stop_propagation();
                    }

                    _ => {}
                }
            }
        }))
        .child(
            div()
                .text_base()
                .text_color(rgb(0xdddddd))
                .child("No matching items"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x888888))
                .child("Try a different search or filter."),
        )
        .child(
            div()
                .id("reset-search")
                .cursor_pointer()
                .mt_2()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x303030))
                .text_sm()
                .text_color(rgb(0xdddddd))
                .hover(|style| style.bg(rgb(0x404040)))
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();

                    this.clear_search(window, cx);

                    this.set_search_filter(crate::models::search::SearchFilter::All, cx);

                    this.selection.focus.focus(window, cx);
                }))
                .child("Clear filters"),
        )
}
