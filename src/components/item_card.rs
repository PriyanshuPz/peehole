use gpui::{
    Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, rgb, rgba,
};

use gpui_component::input::{Input, InputState};

use crate::{app::PeeHole, models::item::Item};

pub fn item_card(
    item: &Item,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let id = item.id;

    div()
        .id(id.to_string())
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded_lg()
        .cursor_pointer()
        .border_1()
        .border_color(rgba(if selected { 0x2563EBFF } else { 0xFFFFFF12 }))
        .bg(rgba(if selected { 0x2563EB20 } else { 0xFFFFFF08 }))
        .hover(move |style| style.bg(rgba(if selected { 0x2563EB30 } else { 0xFFFFFF12 })))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                this.begin_pending_drag(id, event.position);

                cx.stop_propagation();
            }),
        )
        .on_click(
            cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                this.cancel_pending_drag();
                cx.stop_propagation();

                if this.editing_item == Some(id) {
                    return;
                }

                if this.editing_item.is_some() {
                    this.cancel_rename(window, cx);
                }

                this.grid_focus.focus(window, cx);

                let modifiers = event.modifiers();

                match event.click_count() {
                    1 => {
                        this.select_item(id, modifiers.control, modifiers.shift);
                    }

                    2 => {
                        this.open_item(id, cx);
                    }

                    _ => {}
                }

                cx.notify();
            }),
        )
}

pub fn card_label(
    item: &Item,
    rename_input: Option<&Entity<InputState>>,
    _cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let label = item.display_label();

    if let Some(input) = rename_input {
        div()
            .id("rename-label")
            .w_full()
            .min_w_0()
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
            .w_full()
            .min_w_0()
            .text_sm()
            .truncate()
            .text_color(rgb(0xdddddd))
            .child(label)
            .into_any_element()
    }
}
