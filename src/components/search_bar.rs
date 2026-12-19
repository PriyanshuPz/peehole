use std::time::Duration;

use gpui::{Animation, AnimationExt, Context, MouseButton, div, prelude::*, px};

use gpui_component::input::Input;

use crate::{
    app::state::PeeHole,
    components::item_icon_mapper::svg_icon,
    state::search::{SearchFilter, SearchState},
    theme::{PeeholeTheme, colors::ThemeColors},
};

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn search_bar(
    search: &SearchState,
    visible_count: usize,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(140);

    div()
        .id("search-bar")
        .w_full()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .px_3()
        .pt_2()
        .pb_2()
        .gap(px(6.0))
        .when_some(search.input(), |root, input| {
            root.child(
                div()
                    .id("search-input-container")
                    .w_full()
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px_2()
                    .rounded(px(8.0))
                    .bg(colors.surface.opacity(0.8))
                    .border_1()
                    .border_color(colors.border.opacity(0.5))
                    .hover(move |style| style.bg(colors.surface).border_color(colors.border_hover))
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
                        svg_icon("search")
                            .size(px(14.0))
                            .text_color(colors.foreground_subtle),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(input)
                                .appearance(false)
                                .w_full()
                                .text_sm()
                                .text_color(colors.foreground),
                        ),
                    )
                    .when(search.query.is_empty(), |container| {
                        container.child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(colors.foreground_subtle.opacity(0.8))
                                .child("Ctrl F"),
                        )
                    })
                    .when(!search.query.is_empty(), |container| {
                        container.child(clear_button(colors, duration, cx))
                    }),
            )
        })
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .id("search-filters")
                        .flex()
                        .items_center()
                        .gap(px(2.0))
                        .p(px(2.0))
                        .rounded(px(7.0))
                        .bg(colors.surface.opacity(0.65))
                        .children(
                            [
                                ("All", SearchFilter::All),
                                ("Files", SearchFilter::Files),
                                ("Text", SearchFilter::Text),
                            ]
                            .into_iter()
                            .map(|(label, filter)| {
                                filter_button(label, filter, search.filter, colors, duration, cx)
                            }),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child(format!("{visible_count} items")),
                ),
        )
}

fn clear_button(
    colors: ThemeColors,
    duration: Duration,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let button = div()
        .id("clear-search")
        .size(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .bg(colors.surface_active)
        .hover(move |style| style.bg(colors.border_hover))
        .on_click(cx.listener(|this, _, window, cx| {
            cx.stop_propagation();
            this.clear_search(window, cx);
        }))
        .child(
            svg_icon("x")
                .size(px(11.0))
                .text_color(colors.foreground_muted),
        );

    if duration.is_zero() {
        button.into_any_element()
    } else {
        button
            .with_animation(
                "clear-search-enter",
                Animation::new(duration).with_easing(ease_out),
                |element, progress| element.opacity(progress),
            )
            .into_any_element()
    }
}

fn filter_button(
    label: &'static str,
    filter: SearchFilter,
    active_filter: SearchFilter,
    colors: ThemeColors,
    duration: Duration,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let active = filter == active_filter;

    div()
        .id(label)
        .relative()
        .w(px(46.0))
        .h(px(23.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .cursor_pointer()
        .text_xs()
        .text_color(if active {
            colors.foreground
        } else {
            colors.foreground_muted
        })
        .hover(move |style| style.bg(colors.surface_hover.opacity(0.5)))
        .active(move |style| style.bg(colors.surface_active))
        .when(active, |button| {
            button.child(filter_background(colors, duration))
        })
        .child(div().relative().child(label))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();

            this.set_search_filter(filter, cx);
            this.selection.focus.focus(window, cx);
        }))
}

fn filter_background(colors: ThemeColors, duration: Duration) -> impl IntoElement {
    let background = div()
        .absolute()
        .inset_0()
        .rounded(px(5.0))
        .bg(colors.surface_active);

    if duration.is_zero() {
        background.into_any_element()
    } else {
        background
            .with_animation(
                "filter-background",
                Animation::new(duration).with_easing(ease_out),
                |element, progress| element.opacity(progress),
            )
            .into_any_element()
    }
}
