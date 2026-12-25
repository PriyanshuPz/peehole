use gpui::{Context, IntoElement, MouseButton, ParentElement, Window, div, prelude::*, px};

use crate::{
    app::state::Stow,
    components::{cards::card_size::GridLayout, list_view::list_view, masonry_view::masonry_view},
    models::item::{Item, ItemContent},
    platform::drag_n_drop::{
        DropContent,
        clipboard::{contains_image, contains_text},
    },
    state::{editor::EditorState, selection::SelectionState},
};

pub fn items_view(
    items: &Vec<&Item>,
    selection: &SelectionState,
    editor: &EditorState,
    window: &Window,
    cx: &mut Context<Stow>,
) -> impl IntoElement + use<> {
    const PADDING: f32 = 12.0;
    const TOP_PADDING: f32 = 4.0;

    let layout = GridLayout::new(f32::from(window.viewport_size().width));

    let use_list_view = layout.columns == 1;

    let content = if use_list_view {
        list_view(items, selection.items(), editor, cx).into_any_element()
    } else {
        masonry_view(layout, items, selection.items(), editor, cx).into_any_element()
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
        .track_focus(&selection.focus)
        // Background click
        .on_click(cx.listener(|this, _, window, cx| {
            cx.stop_propagation();

            if this.editor.is_editing_text() {
                return;
            }

            if this.editor.is_renaming() {
                this.cancel_rename(window, cx);
            }

            this.drag.cancel();
            this.selection.clear();
            this.selection.focus.focus(window, cx);

            cx.notify();
        }))
        // Workspace context menu
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                if this.editor.is_active() {
                    return;
                }

                this.open_workspace_context_menu(event.position, window, cx);
            }),
        )
        // Workspace keyboard shortcuts
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            let ctrl = event.keystroke.modifiers.control;

            if this.editor.is_active() {
                if key == "escape" {
                    this.cancel_edit(window, cx);
                    cx.stop_propagation();
                }

                return;
            }

            if this.context_menu.is_some() {
                if key == "escape" {
                    this.close_context_menu(cx);
                }

                cx.stop_propagation();
                return;
            }

            match key {
                // Search
                "f" if ctrl => {
                    this.focus_search(window, cx);
                }

                // Open selected item
                "enter" => {
                    if let Some(id) = this.selection.single() {
                        this.open_item(id, cx);
                    }
                }

                // Remove selected items
                "delete" => {
                    this.delete_selected(cx);
                }

                // Rename file or edit text
                "f2" => {
                    if let Some(id) = this.selection.single() {
                        let is_text = this
                            .workspace
                            .active_session
                            .items
                            .iter()
                            .find(|item| item.id == id)
                            .is_some_and(|item| matches!(&item.content, ItemContent::Text { .. }));

                        if is_text {
                            this.start_text_edit(id, window, cx);
                        } else {
                            this.start_rename(id, window, cx);
                        }
                    }
                }

                "a" if ctrl => {
                    this.select_all_visible();
                }

                "v" if ctrl => {
                    if contains_image() {
                        tracing::warn!("Image paste is not supported yet");
                    } else if contains_text() {
                        if let Some(clipboard) = cx.read_from_clipboard() {
                            if let Some(text) = clipboard.text() {
                                this.handle_drop(DropContent::Text(text.to_string()), cx);
                            }
                        }
                    }
                }

                "escape" => {
                    if !this.search.query.is_empty() {
                        this.clear_search(window, cx);
                    } else {
                        this.selection.clear();
                    }
                }

                _ => return,
            }

            cx.stop_propagation();
            cx.notify();
        }))
        // Workspace content
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .px(px(PADDING))
                .pt(px(TOP_PADDING))
                .pb(px(PADDING))
                .child(content),
        );

    // Transparent viewport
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
}
