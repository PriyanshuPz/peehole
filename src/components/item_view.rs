use std::collections::HashSet;

use gpui::{
    Context, Entity, FocusHandle, IntoElement, MouseButton, ParentElement, Window, div, prelude::*,
    px,
};

use gpui_component::{input::InputState, scroll::ScrollableElement};
use uuid::Uuid;

use crate::{
    app::PeeHole,
    components::{cards::card_size::GridLayout, list_view::list_view, masonry_view::masonry_view},
    models::item::{Item, ItemContent},
};

pub fn items_view(
    items: &Vec<&Item>,
    grid_focus: &FocusHandle,
    selected_items: &HashSet<Uuid>,
    renaming_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    scroll_handle: &gpui::ScrollHandle,
    window: &Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    const PADDING: f32 = 12.0;

    let layout = GridLayout::new(f32::from(window.viewport_size().width));
    let use_list_view = layout.columns == 1;

    let content = if use_list_view {
        list_view(items, selected_items, renaming_item, rename_input, cx).into_any_element()
    } else {
        masonry_view(
            layout,
            items,
            selected_items,
            renaming_item,
            rename_input,
            cx,
        )
        .into_any_element()
    };

    let scroll_area = div()
        .id("items-view")
        .w_full()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .track_scroll(scroll_handle)
        .track_focus(grid_focus)
        .track_scroll(scroll_handle)
        .track_focus(grid_focus)
        .on_click(cx.listener(|this, _, window, cx| {
            if this.editing_item.is_some() {
                this.cancel_rename(window, cx);
                cx.stop_propagation();
            }

            this.selected_items.clear();
            this.selection_anchor = None;
            this.grid_focus.focus(window, cx);

            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                this.open_workspace_context_menu(event.position, window, cx);
            }),
        )
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if this.rename_input.is_some() {
                if event.keystroke.key == "escape" {
                    this.cancel_rename(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            if this.editing_text_item.is_some() {
                if event.keystroke.key == "escape" {
                    this.cancel_text_edit(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            if this.context_menu.is_some() {
                if event.keystroke.key == "escape" {
                    this.close_context_menu(cx);
                }

                cx.stop_propagation();
                return;
            }

            if event.keystroke.modifiers.control && event.keystroke.key == "f" {
                this.focus_search(window, cx);

                cx.stop_propagation();
                return;
            }

            match event.keystroke.key.as_str() {
                "delete" => {
                    this.delete_selected();
                }

                "f2" => {
                    if this.selected_items.len() == 1 {
                        if let Some(id) = this.selected_items.iter().next().copied() {
                            let is_text = this
                                .workspace
                                .active_session
                                .items
                                .iter()
                                .find(|item| item.id == id)
                                .is_some_and(|item| {
                                    matches!(&item.content, ItemContent::Text { .. })
                                });

                            if is_text {
                                this.start_text_edit(id, window, cx);
                            } else {
                                this.start_rename(id, window, cx);
                            }
                        }
                    }
                }

                "a" if event.keystroke.modifiers.control => {
                    this.select_all_visible();
                }

                "v" if event.keystroke.modifiers.control => {
                    if let Some(clipboard) = cx.read_from_clipboard() {
                        if let Some(text) = clipboard.text() {
                            this.add_text(text.to_string());
                        }
                    }
                }

                "escape" => {
                    if !this.search.query.is_empty() {
                        this.clear_search(window, cx);
                    } else {
                        this.selected_items.clear();
                        this.selection_anchor = None;
                    }
                }

                _ => return,
            }

            cx.stop_propagation();
            cx.notify();
        }))
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .p(px(PADDING))
                .child(content),
        );

    div()
        .id("items-viewport")
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(scroll_area)
        .vertical_scrollbar(scroll_handle)
}
