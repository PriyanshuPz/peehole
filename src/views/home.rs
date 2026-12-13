use std::{collections::HashSet, ffi::OsStr};

use gpui::{
    Context, Entity, ExternalPaths, FocusHandle, IntoElement, Window, div, prelude::*, rgb, rgba,
};
use gpui_component::input::InputState;
use uuid::Uuid;

use crate::{
    app::PeeHole,
    components::item_view::items_view,
    models::{item::Item, workspace::Workspace},
    storage::save_workspace,
};

pub fn home_page(
    workspace: &Workspace,
    selected_items: &HashSet<Uuid>,
    focus: &FocusHandle,
    editing_item: Option<Uuid>,
    rename_input: Option<&Entity<InputState>>,
    _window: &mut Window,

    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    div()
        .id("home-drop-zone")
        .size_full()
        .flex()
        .flex_col()
        .p_3()
        .drag_over(|style, _: &ExternalPaths, _, _| style.bg(rgba(0x2563EB20)))
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            let items = &mut this.workspace.active_session.items;

            for path in paths.paths() {
                if !items.iter().any(|item| &item.path == path) {
                    let name = path
                        .file_name()
                        .unwrap_or(OsStr::new("untitled"))
                        .to_string_lossy()
                        .into_owned();
                    items.push(Item::new(path.clone(), name));
                }
            }

            if let Err(err) = save_workspace(&this.workspace) {
                eprintln!("Failed to save workspace: {err}");
            }

            cx.notify();
        }))
        .child(if workspace.active_session.items.is_empty() {
            empty_view().into_any_element()
        } else {
            items_view(
                &workspace.active_session.items,
                selected_items,
                focus,
                editing_item,
                rename_input,
                cx,
            )
            .into_any_element()
        })
}

fn empty_view() -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .border_1()
        .border_dashed()
        .border_color(rgba(0xFFFFFF25))
        .rounded_lg()
        .child(
            div()
                .text_lg()
                .text_color(rgb(0xdddddd))
                .child("Drop files here"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x888888))
                .child("Drag files or folders into Peehole"),
        )
}
