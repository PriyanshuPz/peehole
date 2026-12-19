use gpui::{Context, Entity, MouseButton, div, prelude::*, px, rgb, rgba};

use gpui_component::{
    StyledExt,
    input::{Textarea, TextareaState},
};

use crate::app::state::PeeHole;

pub fn text_edit_modal(
    input: &Entity<TextareaState>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let count = input.read(cx).value().chars().count();

    div()
        .id("text-edit-overlay")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(rgba(0x000000B3))
        .flex()
        .items_center()
        .justify_center()
        .p_3()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(|_, _, cx| {
            cx.stop_propagation();
        })
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                this.cancel_text_edit(window, cx);
                cx.stop_propagation();
            }

            if event.keystroke.key == "enter" && event.keystroke.modifiers.control {
                this.save_text_edit(window, cx);
                cx.stop_propagation();
            }
        }))
        .child(
            div()
                .id("text-edit-modal")
                .w_full()
                .max_w(px(560.0))
                .h_full()
                .max_h(px(420.0))
                .min_h_0()
                .flex()
                .flex_col()
                .rounded_xl()
                .border_1()
                .border_color(rgb(0x3d3d3d))
                .bg(rgb(0x242424))
                .shadow_lg()
                .overflow_hidden()
                // Header
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .flex_shrink_0()
                        .px_4()
                        .py_3()
                        .border_b_1()
                        .border_color(rgb(0x333333))
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(rgb(0xeeeeee))
                                .child("Edit text"),
                        )
                        .child(
                            div()
                                .id("close-text-modal")
                                .cursor_pointer()
                                .rounded_md()
                                .px_2()
                                .py_1()
                                .text_color(rgb(0xaaaaaa))
                                .hover(|style| style.bg(rgb(0x353535)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();

                                    this.cancel_text_edit(window, cx);
                                }))
                                .child("×"),
                        ),
                )
                // Editor
                .child(
                    div().w_full().flex_1().min_h_0().p_3().child(
                        div()
                            .size_full()
                            .min_h_0()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(0x404040))
                            .bg(rgb(0x151515))
                            .overflow_hidden()
                            .child(
                                Textarea::new(input)
                                    .size_full()
                                    .bg(rgb(0x191919))
                                    .text_sm()
                                    .text_color(rgb(0xe5e5e5)),
                            ),
                    ),
                )
                // Footer
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .flex_shrink_0()
                        .px_3()
                        .py_3()
                        .gap_2()
                        .border_t_1()
                        .border_color(rgb(0x333333))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x888888))
                                .child(format!("{count} chars")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .id("cancel-text-edit")
                                        .cursor_pointer()
                                        .rounded_md()
                                        .px_3()
                                        .py_2()
                                        .text_sm()
                                        .text_color(rgb(0xaaaaaa))
                                        .hover(|style| style.bg(rgb(0x303030)))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            cx.stop_propagation();

                                            this.cancel_text_edit(window, cx);
                                        }))
                                        .child("Cancel"),
                                )
                                .child(
                                    div()
                                        .id("save-text-edit")
                                        .cursor_pointer()
                                        .rounded_md()
                                        .px_3()
                                        .py_2()
                                        .text_sm()
                                        .bg(rgb(0x28549a))
                                        .text_color(rgb(0xffffff))
                                        .hover(|style| style.bg(rgb(0x3568bd)))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            cx.stop_propagation();

                                            this.save_text_edit(window, cx);
                                        }))
                                        .child("Save"),
                                ),
                        ),
                ),
        )
}
