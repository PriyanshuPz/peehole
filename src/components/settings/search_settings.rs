use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};

use crate::{
    app::state::PeeHole,
    components::{item_icon_mapper::svg_icon, section::section, separator::separator},
    models::settings::{SearchAction, SearchTarget},
    state::settings::SettingsState,
    theme::PeeholeTheme,
};

const ROW_PADDING: f32 = 10.0;

fn target_id(target: SearchTarget) -> &'static str {
    match target {
        SearchTarget::Text => "search-text-action",
        SearchTarget::Executable => "search-executable-action",
        SearchTarget::File => "search-file-action",
    }
}

fn action_option(
    target: SearchTarget,
    action: SearchAction,
    index: usize,
    selected: bool,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    let label = match action {
        SearchAction::Open => "Open",
        SearchAction::Copy => "Copy",
        SearchAction::Drag => "Drag",
    };

    div()
        .id((target_id(target), index))
        .flex_1()
        .min_w_0()
        .h(px(32.0))
        .px_1()
        .rounded(px(7.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .border_1()
        .border_color(if selected {
            colors.accent.opacity(0.5)
        } else {
            colors.border
        })
        .bg(if selected {
            colors.selection
        } else {
            colors.background.opacity(0.5)
        })
        .hover(move |style| style.bg(colors.surface_hover))
        .child(
            div()
                .text_xs()
                .text_color(if selected {
                    colors.accent
                } else {
                    colors.foreground
                })
                .child(label),
        )
        .when(selected, |el| {
            el.child(svg_icon("check").size(px(12.0)).text_color(colors.accent))
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Err(error) = this.settings.set_search_action(target, action) {
                crate::error::report_error("settings.search_action", &error);
            }

            cx.notify();
        }))
}

fn action_row(
    target: SearchTarget,
    title: &'static str,
    description: &'static str,
    selected: SearchAction,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(ROW_PADDING))
        .child(div().text_sm().text_color(colors.foreground).child(title))
        .child(
            div()
                .text_xs()
                .text_color(colors.foreground_subtle)
                .child(description),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(4.0))
                .children(
                    SearchAction::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(index, action)| {
                            action_option(target, action, index, selected == action, cx)
                        }),
                ),
        )
}

pub fn search_settings(
    state: &SettingsState,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let colors = PeeholeTheme::global(cx).colors;

    section(
        "SEARCH ACTIONS",
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(action_row(
                SearchTarget::Text,
                "Text snippets",
                "Default action for text snippets.",
                state.search_action(SearchTarget::Text),
                cx,
            ))
            .child(separator(colors))
            .child(action_row(
                SearchTarget::Executable,
                "Executables",
                "Default action for executable files.",
                state.search_action(SearchTarget::Executable),
                cx,
            ))
            .child(separator(colors))
            .child(action_row(
                SearchTarget::File,
                "Files and folders",
                "Default action for other files and folders.",
                state.search_action(SearchTarget::File),
                cx,
            )),
        colors,
    )
}
