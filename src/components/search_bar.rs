use gpui::{Context, MouseButton, div, prelude::*, px, rgb};

use gpui_component::input::Input;

use crate::{
    app::state::PeeHole,
    components::item_icon_mapper::svg_icon,
    state::search::{SearchFilter, SearchState},
};

pub fn search_bar(
    search: &SearchState,
    visible_count: usize,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    div()
        .id("search-bar")
        .w_full()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_2()
        .gap_2()
        .when_some(search.input(), |root, input| {
            root.child(
                div()
                    .id("search-input-container")
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .rounded_md()
                    .bg(rgb(0x222222))
                    .border_1()
                    .border_color(rgb(0x383838))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            this.clear_search(window, cx);
                            this.selection.focus.focus(window, cx);

                            cx.stop_propagation();
                        }
                    }))
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(input)
                                .appearance(false)
                                .w_full()
                                .text_sm()
                                .text_color(rgb(0xdddddd)),
                        ),
                    )
                    .when(!search.query.is_empty(), |container| {
                        container.child(
                            div()
                                .id("clear-search")
                                .cursor_pointer()
                                .rounded_md()
                                .text_color(rgb(0xaaaaaa))
                                .hover(|style| style.bg(rgb(0x353535)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.clear_search(window, cx);
                                }))
                                .child(svg_icon("x").size(px(16.0))),
                        )
                    }),
            )
        })
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .pb_1()
                .child(
                    div().flex().items_center().gap_1().children(
                        [
                            ("All", SearchFilter::All),
                            ("Files", SearchFilter::Files),
                            ("Text", SearchFilter::Text),
                        ]
                        .into_iter()
                        .map(|(label, filter)| filter_button(label, filter, search.filter, cx)),
                    ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x888888))
                        .child(format!("{visible_count} items")),
                ),
        )
}

fn filter_button(
    label: &'static str,
    filter: SearchFilter,
    active_filter: SearchFilter,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let active = filter == active_filter;

    div()
        .id(label)
        .cursor_pointer()
        .rounded_md()
        .px_3()
        .py_1()
        .text_xs()
        .bg(if active { rgb(0x363636) } else { rgb(0x181818) })
        .text_color(if active { rgb(0xeeeeee) } else { rgb(0x999999) })
        .hover(|style| style.bg(rgb(0x303030)))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();

            this.set_search_filter(filter, cx);
            this.selection.focus.focus(window, cx);
        }))
        .child(label)
}
