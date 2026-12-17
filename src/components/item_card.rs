use gpui::{
    AppContext, Context, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled,
    div, rgb, rgba,
};

use crate::{
    app::PeeHole,
    components::drag_item::DragItem,
    models::item::{Item, ItemContent},
    platform::drag_n_drop::drag_text,
};

pub fn item_card(
    item: &Item,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let id = item.id;
    let label = item.display_label();

    let native_text = match &item.content {
        ItemContent::Text { text } => Some(text.clone()),
        _ => None,
    };

    div()
        .id(id.to_string())
        .flex()
        .flex_col()
        .size_full()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded_lg()
        .cursor_pointer()
        .border_1()
        .border_color(rgba(if selected { 0x2563EBFF } else { 0xFFFFFF12 }))
        .bg(rgba(if selected { 0x2563EB20 } else { 0xFFFFFF08 }))
        .hover(|style| style.bg(rgba(0xFFFFFF12)))
        .on_click(
            cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                cx.stop_propagation();

                this.grid_focus.focus(window, cx);

                if event.click_count() == 2 {
                    this.open_item(id, cx);
                } else {
                    let modifiers = event.modifiers();

                    this.select_item(id, modifiers.control, modifiers.shift);
                }

                cx.notify();
            }),
        )
        .on_drag(DragItem { id, label }, move |item, _, _, cx| {
            if let Some(text) = native_text.clone() {
                cx.defer(move |_| {
                    if let Err(err) = drag_text(&text) {
                        eprintln!("Text drag failed: {err}");
                    }
                });
            }

            cx.new(|_| item.clone())
        })
        .drag_over(|style, _: &DragItem, _, _| style.border_color(rgb(0x2563EB)))
        .on_drop(cx.listener(move |this, item: &DragItem, _, cx| {
            this.reorder_item(item.id, id);
            cx.notify();
        }))
}

use gpui::{Entity, IntoElement, MouseButton};
use gpui_component::input::{Input, InputState};

pub fn card_label(
    item: &Item,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let id = item.id;
    let label = item.display_label();

    if let Some(input) = rename_input {
        div()
            .id("rename-label")
            .w_full()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_click(|_, _, cx| {
                cx.stop_propagation();
            })
            .child(Input::new(input).appearance(false))
            .into_any_element()
    } else {
        div()
            .id("item-label")
            .w_full()
            .text_sm()
            .truncate()
            .cursor_text()
            .text_color(rgb(0xdddddd))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();

                this.selected_items.clear();
                this.selected_items.insert(id);
                this.selection_anchor = Some(id);

                this.start_rename(id, window, cx);
            }))
            .into_any_element()
    }
}
