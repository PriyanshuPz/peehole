use gpui::{Context, MouseButton, Window, div, prelude::*, px, rgb};

use crate::{
    app::state::PeeHole,
    models::context_menu::{ContextMenuAction, ContextMenuState, ContextMenuTarget},
};

const MENU_WIDTH: f32 = 210.0;
const ITEM_HEIGHT: f32 = 32.0;
const MENU_PADDING: f32 = 6.0;
const WINDOW_MARGIN: f32 = 8.0;

struct MenuEntry {
    label: &'static str,
    shortcut: &'static str,
    action: ContextMenuAction,
    destructive: bool,
}

impl MenuEntry {
    fn new(label: &'static str, shortcut: &'static str, action: ContextMenuAction) -> Self {
        Self {
            label,
            shortcut,
            action,
            destructive: false,
        }
    }

    fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}

fn menu_entries(target: ContextMenuTarget) -> Vec<MenuEntry> {
    use ContextMenuAction::*;

    match target {
        ContextMenuTarget::File(_) => vec![
            MenuEntry::new("Open", "Enter", Open),
            MenuEntry::new("Open file location", "", OpenLocation),
            MenuEntry::new("Copy path", "", CopyPath),
            MenuEntry::new("Rename", "F2", Rename),
            MenuEntry::new("Remove", "Del", Remove).destructive(),
        ],

        ContextMenuTarget::Text(_) => vec![
            MenuEntry::new("Open in Notepad", "Enter", Open),
            MenuEntry::new("Copy text", "", CopyText),
            MenuEntry::new("Edit text", "F2", EditText),
            MenuEntry::new("Remove", "Del", Remove).destructive(),
        ],

        ContextMenuTarget::Selection => {
            vec![MenuEntry::new("Remove selected", "Del", Remove).destructive()]
        }

        ContextMenuTarget::Workspace => vec![
            MenuEntry::new("Paste text", "Ctrl+V", Paste),
            MenuEntry::new("Select all", "Ctrl+A", SelectAll),
        ],
    }
}

pub fn context_menu(
    state: &ContextMenuState,
    window: &Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement {
    let entries = menu_entries(state.target);

    let menu_height = entries.len() as f32 * ITEM_HEIGHT + MENU_PADDING * 2.0 + 2.0;

    let viewport = window.viewport_size();

    let max_x = (f32::from(viewport.width) - MENU_WIDTH - WINDOW_MARGIN).max(WINDOW_MARGIN);

    let max_y = (f32::from(viewport.height) - menu_height - WINDOW_MARGIN).max(WINDOW_MARGIN);

    let x = f32::from(state.position.x).clamp(WINDOW_MARGIN, max_x);

    let y = f32::from(state.position.y).clamp(WINDOW_MARGIN, max_y);

    let mut menu = div()
        .id("context-menu-panel")
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(MENU_WIDTH))
        .flex()
        .flex_col()
        .p(px(MENU_PADDING))
        .rounded_lg()
        .bg(rgb(0x242424))
        .border_1()
        .border_color(rgb(0x414141))
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());

    for (index, entry) in entries.into_iter().enumerate() {
        let action = entry.action;

        let color = if entry.destructive {
            rgb(0xef8888)
        } else {
            rgb(0xdddddd)
        };

        menu = menu.child(
            div()
                .id(("context-menu-entry", index))
                .w_full()
                .h(px(ITEM_HEIGHT))
                .flex()
                .items_center()
                .justify_between()
                .px_2()
                .rounded_md()
                .cursor_pointer()
                .text_sm()
                .text_color(color)
                .hover(|style| style.bg(rgb(0x353535)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();

                    this.execute_context_menu_action(action, window, cx);
                }))
                .child(entry.label)
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x888888))
                        .child(entry.shortcut),
                ),
        );
    }

    div()
        .id("context-menu-overlay")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.close_context_menu(cx);
                cx.stop_propagation();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                this.close_context_menu(cx);
                cx.stop_propagation();
            }),
        )
        .child(menu)
}
