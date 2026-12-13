use crate::components::item_icon_mapper::item_icon;
use crate::components::text_card::text_card;
use crate::models::item::ItemContent;
use crate::models::item_kind::ItemKind;
use crate::{app::PeeHole, components::drag_item::DragItem, models::item::Item};
use gpui::Entity;
use gpui::{
    AppContext, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};
use gpui_component::input::{Input, InputState};

use crate::platform::drag_n_drop::drag_files;
use gpui::MouseButton;

pub fn file_card(
    item: &Item,
    selected: bool,
    rename_input: Option<&Entity<InputState>>,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let id = item.id;

    let label = item.display_label();

    let content = match &item.content {
        ItemContent::Text { text } => text_card(text).into_any_element(),

        ItemContent::File { path } => item_icon(path).into_any_element(),
    };

    let (width, height) = match item.kind() {
        ItemKind::Text => (228.0, 160.0),
        _ => (110.0, 120.0),
    };

    div()
        .id(id.to_string())
        .w(px(width))
        .h(px(height))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .p_2()
        .rounded_lg()
        .cursor_pointer()
        .border_1()
        .border_color(rgba(if selected { 0x2563EBFF } else { 0xFFFFFF00 }))
        .bg(rgba(if selected { 0x2563EB30 } else { 0xFFFFFF08 }))
        .hover(|style| style.bg(rgba(0xFFFFFF15)))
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
        .on_drag(
            DragItem {
                id,
                label: label.clone(),
            },
            |item, _, _, cx| cx.new(|_| item.clone()),
        )
        .drag_over(|style, _: &DragItem, _, _| style.border_color(rgb(0x2563EB)))
        .on_drop(cx.listener(move |this, item: &DragItem, _, cx| {
            this.reorder_item(item.id, id);
            cx.notify();
        }))
        .child(
            div().text_3xl().child(
                div()
                    .id("native-drag")
                    .cursor_pointer()
                    .child(content)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();

                            let paths = this.get_drag_paths(id);

                            if paths.is_empty() {
                                return;
                            }

                            cx.defer(move |_| {
                                if let Err(err) = drag_files(&paths) {
                                    eprintln!("Native drag failed: {err}");
                                }
                            });
                        }),
                    ),
            ),
        )
        .child(if let Some(input) = rename_input {
            div()
                .id("rename-label")
                .w_full()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| {
                    cx.stop_propagation();
                })
                .child(Input::new(input).appearance(false))
                .into_any_element()
        } else {
            div()
                .id("item-label")
                .w_full()
                .text_center()
                .text_xs()
                .truncate()
                .cursor_text()
                .text_color(rgb(0xaaaaaa))
                .child(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();

                    this.selected_items.clear();
                    this.selected_items.insert(id);

                    this.start_rename(id, window, cx);
                }))
                .into_any_element()
        })
}
