use gpui::{
    Animation, AnimationExt, Context, FocusHandle, IntoElement, MouseButton, Window, div,
    prelude::*, px,
};

use crate::{
    animation::ease_out,
    app::state::PeeHole,
    components::{item_icon_mapper::svg_icon, item_view::items_view, search_bar::search_bar},
    models::{item::Item, workspace::Workspace},
    platform::drag_n_drop::DropContent,
    state::{
        editor::EditorState,
        search::{SearchFilter, SearchState},
        selection::SelectionState,
    },
    theme::{PeeholeTheme, colors::ThemeColors},
};

pub fn home_page(
    workspace: &Workspace,
    selection: &SelectionState,
    editor: &EditorState,
    search: &SearchState,
    window: &mut Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let visible_items: Vec<&Item> = workspace
        .active_session
        .items
        .iter()
        .filter(|item| search.matches(item))
        .collect();

    let visible_count = visible_items.len();

    let is_workspace_empty = workspace.active_session.items.is_empty();

    let is_search_empty = visible_items.is_empty() && !is_workspace_empty;

    div()
        .id("home-drop-zone")
        .w_full()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .when(search.is_initialized(), |container| {
            container.child(search_bar(search, visible_count, cx))
        })
        .child(
            div()
                .id("content")
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .overflow_hidden()
                .child(if is_workspace_empty {
                    empty_view(&selection.focus, cx).into_any_element()
                } else if is_search_empty {
                    no_results_view(&selection.focus, cx).into_any_element()
                } else {
                    items_view(&visible_items, selection, editor, window, cx).into_any_element()
                }),
        )
}

fn workspace_state(
    id: &'static str,
    focus: &FocusHandle,
    is_search_state: bool,
    cx: &mut Context<PeeHole>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .track_focus(focus)
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_click(cx.listener(|this, _, window, cx| {
            this.selection.focus.focus(window, cx);
        }))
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
        .on_key_down(
            cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let ctrl = event.keystroke.modifiers.control;

                if this.context_menu.is_some() {
                    if key == "escape" {
                        this.close_context_menu(cx);
                    }

                    cx.stop_propagation();
                    return;
                }

                match key {
                    "escape" if is_search_state => {
                        this.clear_search(window, cx);
                    }

                    "f" if ctrl => {
                        this.focus_search(window, cx);
                    }

                    "v" if ctrl => {
                        if let Some(clipboard) = cx.read_from_clipboard() {
                            if let Some(text) = clipboard.text() {
                                this.handle_drop(DropContent::Text(text.to_string()), cx);
                            }
                        }
                    }

                    _ => return,
                }

                cx.stop_propagation();
                cx.notify();
            }),
        )
}

fn empty_view(focus: &FocusHandle, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(220);

    let content = div()
        .id("empty-workspace-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .px_3()
        .child(
            div()
                .size(px(48.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(14.0))
                .bg(colors.accent.opacity(0.12))
                .child(svg_icon("inbox").size(px(24.0)).text_color(colors.accent)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(3.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(colors.foreground)
                        .child("Drop anything here"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_center()
                        .text_color(colors.foreground_muted)
                        .child("Files, folders and text."),
                ),
        )
        .child(
            div()
                .mt_1()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(keycap("Ctrl", colors))
                .child(keycap("V", colors))
                .child(
                    div()
                        .ml_1()
                        .text_xs()
                        .text_color(colors.foreground_subtle)
                        .child("to paste"),
                ),
        );

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "empty-workspace-enter",
                Animation::new(duration),
                |element, progress| {
                    let progress = ease_out(progress);

                    element
                        .relative()
                        .top(px(6.0 * (1.0 - progress)))
                        .opacity(progress)
                },
            )
            .into_any_element()
    };

    workspace_state("empty-workspace", focus, false, cx)
        .px_3()
        .pt_1()
        .pb_3()
        .child(
            div()
                .flex_1()
                .w_full()
                .min_h_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .border_1()
                .border_dashed()
                .border_color(colors.border_hover.opacity(0.6))
                .bg(colors.surface.opacity(0.15))
                .child(content),
        )
}

fn no_results_view(focus: &FocusHandle, cx: &mut Context<PeeHole>) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(180);

    let content = div()
        .id("no-results-content")
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .size(px(48.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(14.0))
                .bg(colors.surface)
                .child(
                    svg_icon("search-x")
                        .size(px(24.0))
                        .text_color(colors.foreground_muted),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(3.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(colors.foreground)
                        .child("No matching items"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_center()
                        .text_color(colors.foreground_muted)
                        .child("Try a different search or filter."),
                ),
        )
        .child(
            div()
                .id("reset-search")
                .mt_1()
                .h(px(30.0))
                .px_3()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .bg(colors.accent.opacity(0.12))
                .text_sm()
                .text_color(colors.accent)
                .hover(move |style| style.bg(colors.accent.opacity(0.20)))
                .active(move |style| style.bg(colors.accent.opacity(0.28)))
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();

                    this.clear_search(window, cx);
                    this.set_search_filter(SearchFilter::All, cx);

                    this.selection.focus.focus(window, cx);

                    cx.notify();
                }))
                .child(
                    svg_icon("rotate-ccw")
                        .size(px(13.0))
                        .text_color(colors.accent),
                )
                .child("Clear filters"),
        );

    let content = if duration.is_zero() {
        content.into_any_element()
    } else {
        content
            .with_animation(
                "no-results-enter",
                Animation::new(duration),
                |element, progress| element.opacity(ease_out(progress)),
            )
            .into_any_element()
    };

    workspace_state("no-search-results", focus, true, cx)
        .items_center()
        .justify_center()
        .p_3()
        .child(content)
}

fn keycap(label: &'static str, colors: ThemeColors) -> impl IntoElement + use<> {
    div()
        .h(px(20.0))
        .min_w(px(20.0))
        .px(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface_hover)
        .text_xs()
        .text_color(colors.foreground_muted)
        .child(label)
}
