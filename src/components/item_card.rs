use gpui::{
    Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, rgb, rgba,
};

use gpui_component::input::{Input, InputState};

use crate::{app::state::PeeHole, models::item::Item};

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
                if this.context_menu.is_some() || this.editor.is_active() {
                    return;
                }
                this.begin_pending_drag(id, event.position);

                cx.stop_propagation();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                cx.stop_propagation();

                if this.editor.is_active() {
                    return;
                }

                this.open_item_context_menu(id, event.position, window, cx);
            }),
        )
        .on_click(
            cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                this.drag.cancel();
                cx.stop_propagation();

                // Ignore clicks on the item currently being edited.
                if this.editor.is_editing(id) {
                    return;
                }

                // Prevent interaction with cards behind the text editor.
                if this.editor.is_editing_text() {
                    return;
                }

                // Clicking another item cancels inline renaming.
                if this.editor.is_renaming() {
                    this.cancel_rename(window, cx);
                }

                this.selection.focus.focus(window, cx);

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
    label: String,
    rename_input: Option<&Entity<InputState>>,
) -> impl IntoElement + use<> {
    if let Some(input) = rename_input {
        return div()
            .id("rename-label")
            .w_full()
            .min_w_0()
            .text_sm()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_click(|_, _, cx| {
                cx.stop_propagation();
            })
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .rounded_md()
                    .bg(rgb(0x171717))
                    .border_1()
                    .border_color(rgb(0x454545))
                    .text_color(rgb(0xe5e5e5))
                    .child(
                        Input::new(input)
                            .appearance(false)
                            .w_full()
                            .text_sm()
                            .text_color(rgb(0xe5e5e5)),
                    ),
            )
            .into_any_element();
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
