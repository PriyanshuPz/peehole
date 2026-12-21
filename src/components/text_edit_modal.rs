use gpui::{Animation, AnimationExt, Context, Entity, MouseButton, div, prelude::*, px};

use gpui_component::{
    StyledExt,
    input::{Textarea, TextareaState},
};

use crate::{animation::spring_out, app::state::PeeHole, theme::PeeholeTheme};

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn text_edit_modal(
    input: &Entity<TextareaState>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;

    let backdrop_duration = theme.duration(180);
    let modal_duration = theme.duration(280);

    let count = input.read(cx).value().chars().count();

    let backdrop = div().absolute().inset_0().bg(colors.overlay);

    let backdrop = if backdrop_duration.is_zero() {
        backdrop.into_any_element()
    } else {
        backdrop
            .with_animation(
                "text-editor-backdrop-enter",
                Animation::new(backdrop_duration).with_easing(ease_out),
                |element, progress| element.opacity(progress),
            )
            .into_any_element()
    };

    let modal = div()
        .id("text-edit-modal")
        .relative()
        .w_full()
        .max_w(px(560.0))
        .h_full()
        .max_h(px(420.0))
        .min_h_0()
        .flex()
        .flex_col()
        .rounded(px(22.0))
        .border_1()
        .border_color(colors.border.opacity(0.65))
        .bg(colors.surface)
        .shadow_lg()
        .overflow_hidden()
        .child(
            div()
                .w_full()
                .h(px(48.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .px_3()
                .child(
                    div().flex_1().flex().items_center().justify_start().child(
                        div()
                            .id("cancel-text-edit")
                            .h(px(28.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .text_sm()
                            .text_color(colors.accent)
                            .hover(move |style| style.bg(colors.accent.opacity(0.08)))
                            .active(move |style| style.bg(colors.accent.opacity(0.15)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.cancel_text_edit(window, cx);
                            }))
                            .child("Cancel"),
                    ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .font_semibold()
                        .text_color(colors.foreground)
                        .child("Edit text"),
                )
                .child(
                    div().flex_1().flex().items_center().justify_end().child(
                        div()
                            .id("save-text-edit")
                            .h(px(28.0))
                            .px_3()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(colors.accent)
                            .text_sm()
                            .font_semibold()
                            .text_color(colors.accent_foreground)
                            .hover(move |style| style.bg(colors.accent.opacity(0.85)))
                            .active(move |style| style.bg(colors.accent.opacity(0.7)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.save_text_edit(window, cx);
                            }))
                            .child("Done"),
                    ),
                ),
        )
        .child(
            div().w_full().flex_1().min_h_0().px_3().child(
                div()
                    .id("text-editor-surface")
                    .size_full()
                    .min_h_0()
                    .rounded(px(14.0))
                    .bg(colors.background)
                    .overflow_hidden()
                    .p_2()
                    .child(
                        Textarea::new(input)
                            .appearance(false)
                            .bordered(false)
                            .size_full()
                            .bg(gpui::transparent_black())
                            .border_0()
                            .text_sm()
                            .text_color(colors.foreground),
                    ),
            ),
        )
        .child(
            div()
                .w_full()
                .h(px(36.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child(format!("{count} characters")),
                )
                .child(div().flex().items_center().gap(px(4.0)).children(
                    ["Ctrl", "Enter"].into_iter().map(|key| {
                        div()
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_hover)
                            .px(px(5.0))
                            .py(px(2.0))
                            .text_xs()
                            .text_color(colors.foreground_muted)
                            .child(key)
                    }),
                )),
        );

    // Spring-like drop-in animation
    let modal = if modal_duration.is_zero() {
        modal.into_any_element()
    } else {
        modal
            .with_animation(
                "text-editor-modal-enter",
                Animation::new(modal_duration),
                |element, progress| {
                    let position = spring_out(progress);
                    let opacity = ease_out(progress);

                    let offset = -24.0 * (1.0 - position);

                    element.top(px(offset)).opacity(opacity.clamp(0.0, 1.0))
                },
            )
            .into_any_element()
    };

    // Full-window overlay
    div()
        .id("text-edit-overlay")
        .occlude()
        .absolute()
        .inset_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_2()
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
            } else if event.keystroke.key == "enter" && event.keystroke.modifiers.control {
                this.save_text_edit(window, cx);
                cx.stop_propagation();
            }
        }))
        .child(backdrop)
        .child(modal)
}
