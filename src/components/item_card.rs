use gpui::{
    Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use gpui_component::input::{Input, InputState};

use crate::{
    app::state::PeeHole,
    models::item::Item,
    theme::{PeeholeTheme, colors::ThemeColors},
};

pub fn item_card(
    item: &Item,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    let id = item.id;
    let colors = PeeholeTheme::global(cx).colors;

    let background = if selected {
        colors.selection
    } else {
        colors.surface.opacity(0.65)
    };

    let border = if selected {
        colors.selection_border
    } else {
        colors.border.opacity(0.65)
    };

    let hover_background = if selected {
        colors.accent.opacity(0.20)
    } else {
        colors.surface_hover.opacity(0.85)
    };

    let hover_border = if selected {
        colors.selection_border
    } else {
        colors.border_hover
    };

    let pressed_background = if selected {
        colors.accent.opacity(0.28)
    } else {
        colors.surface_active
    };

    div()
        .id(id.to_string())
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(px(12.0))
        .cursor_pointer()
        .border_1()
        .border_color(border)
        .bg(background)
        .hover(move |style| style.bg(hover_background).border_color(hover_border))
        .active(move |style| style.bg(pressed_background))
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

                if this.editor.is_editing(id) {
                    return;
                }

                if this.editor.is_editing_text() {
                    return;
                }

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
    colors: ThemeColors,
) -> impl IntoElement + use<> {
    if let Some(input) = rename_input {
        div()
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
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .rounded(px(6.0))
                    .bg(colors.background)
                    .border_1()
                    .border_color(colors.accent)
                    .overflow_hidden()
                    .child(
                        Input::new(input)
                            .appearance(false)
                            .w_full()
                            .text_sm()
                            .text_color(colors.foreground),
                    ),
            )
            .into_any_element()
    } else {
        div()
            .w_full()
            .min_w_0()
            .text_sm()
            .truncate()
            .text_color(colors.foreground)
            .child(label)
            .into_any_element()
    }
}
