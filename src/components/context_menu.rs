use gpui::{Animation, AnimationExt, Context, MouseButton, Window, div, prelude::*, px};

use crate::{
    animation::spring_out,
    app::state::PeeHole,
    components::item_icon_mapper::svg_icon,
    models::context_menu::{ContextMenuAction, ContextMenuState, ContextMenuTarget},
    theme::PeeholeTheme,
};

const MENU_WIDTH: f32 = 220.0;
const ITEM_HEIGHT: f32 = 29.0;
const MENU_PADDING: f32 = 5.0;
const WINDOW_MARGIN: f32 = 6.0;
const SEPARATOR_HEIGHT: f32 = 7.0;

struct MenuEntry {
    label: &'static str,
    icon: &'static str,
    shortcut: &'static str,
    action: ContextMenuAction,
    destructive: bool,
}

impl MenuEntry {
    fn new(
        label: &'static str,
        icon: &'static str,
        shortcut: &'static str,
        action: ContextMenuAction,
    ) -> Self {
        Self {
            label,
            icon,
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
            MenuEntry::new("Open", "arrow-up-right", "Enter", Open),
            MenuEntry::new("Open file location", "folder-open", "", OpenLocation),
            MenuEntry::new("Copy path", "copy", "", CopyPath),
            MenuEntry::new("Rename", "pencil", "F2", Rename),
            MenuEntry::new("Remove", "trash-2", "Del", Remove).destructive(),
        ],

        ContextMenuTarget::Text(_) => vec![
            MenuEntry::new("Open in Notepad", "arrow-up-right", "Enter", Open),
            MenuEntry::new("Copy text", "copy", "", CopyText),
            MenuEntry::new("Edit text", "pencil", "F2", EditText),
            MenuEntry::new("Remove", "trash-2", "Del", Remove).destructive(),
        ],

        ContextMenuTarget::Selection => {
            vec![MenuEntry::new("Remove selected", "trash-2", "Del", Remove).destructive()]
        }

        ContextMenuTarget::Workspace => vec![
            MenuEntry::new("Paste text", "clipboard", "Ctrl+V", Paste),
            MenuEntry::new("Select all", "list-checks", "Ctrl+A", SelectAll),
        ],
    }
}

pub fn context_menu(
    state: &ContextMenuState,
    window: &Window,
    cx: &mut Context<PeeHole>,
) -> impl IntoElement + use<> {
    let theme = PeeholeTheme::global(cx);
    let colors = theme.colors;
    let duration = theme.duration(160);

    let entries = menu_entries(state.target);

    // Account for separators when calculating menu bounds.
    let separator_count = entries
        .iter()
        .enumerate()
        .filter(|(index, entry)| *index > 0 && entry.destructive)
        .count();

    let menu_height = entries.len() as f32 * ITEM_HEIGHT
        + separator_count as f32 * SEPARATOR_HEIGHT
        + MENU_PADDING * 2.0
        + 2.0;

    let viewport = window.viewport_size();

    let max_x = (f32::from(viewport.width) - MENU_WIDTH - WINDOW_MARGIN).max(WINDOW_MARGIN);

    let max_y = (f32::from(viewport.height) - menu_height - WINDOW_MARGIN).max(WINDOW_MARGIN);

    let x = f32::from(state.position.x).clamp(WINDOW_MARGIN, max_x);

    let y = f32::from(state.position.y).clamp(WINDOW_MARGIN, max_y);

    // Floating menu panel
    let mut menu = div()
        .id("context-menu-panel")
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(MENU_WIDTH))
        .flex()
        .flex_col()
        .p(px(MENU_PADDING))
        .rounded(px(12.0))
        .bg(colors.surface)
        .border_1()
        .border_color(colors.border_hover.opacity(0.65))
        .shadow_lg()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_mouse_down(MouseButton::Right, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(|_, _, cx| {
            cx.stop_propagation();
        });

    for (index, entry) in entries.into_iter().enumerate() {
        let action = entry.action;

        let foreground = if entry.destructive {
            colors.danger
        } else {
            colors.foreground
        };

        let icon_color = if entry.destructive {
            colors.danger
        } else {
            colors.foreground_muted
        };

        let hover_background = if entry.destructive {
            colors.danger.opacity(0.10)
        } else {
            colors.surface_hover
        };

        let pressed_background = if entry.destructive {
            colors.danger.opacity(0.18)
        } else {
            colors.surface_active
        };

        // Separate destructive actions from normal actions.
        if index > 0 && entry.destructive {
            menu = menu.child(
                div()
                    .w_full()
                    .h(px(SEPARATOR_HEIGHT))
                    .flex()
                    .items_center()
                    .px_2()
                    .child(div().w_full().h(px(1.0)).bg(colors.border)),
            );
        }

        menu = menu.child(
            div()
                .id(("context-menu-entry", index))
                .w_full()
                .h(px(ITEM_HEIGHT))
                .flex()
                .items_center()
                .gap(px(8.0))
                .px_2()
                .rounded(px(7.0))
                .cursor_pointer()
                .text_sm()
                .text_color(foreground)
                .hover(move |style| style.bg(hover_background))
                .active(move |style| style.bg(pressed_background))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();

                    this.execute_context_menu_action(action, window, cx);
                }))
                // Leading icon
                .child(
                    div()
                        .size(px(16.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(entry.icon).size(px(14.0)).text_color(icon_color)),
                )
                // Action label
                .child(div().flex_1().min_w_0().child(entry.label))
                // Keyboard shortcut
                .when(!entry.shortcut.is_empty(), |row| {
                    row.child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .text_color(colors.foreground_subtle)
                            .child(entry.shortcut),
                    )
                }),
        );
    }

    // Subtle spring-like entrance
    let menu = if duration.is_zero() {
        menu.into_any_element()
    } else {
        menu.with_animation(
            "context-menu-enter",
            Animation::new(duration),
            move |element, progress| {
                let position = spring_out(progress);
                let opacity = 1.0 - (1.0 - progress).powi(3);

                let offset = -5.0 * (1.0 - position);

                element
                    .top(px((y + offset).clamp(WINDOW_MARGIN, max_y)))
                    .opacity(opacity.clamp(0.0, 1.0))
            },
        )
        .into_any_element()
    };

    // Transparent dismissal overlay
    div()
        .id("context-menu-overlay")
        .absolute()
        .inset_0()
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
