use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Styled, Window,
    deferred, div, prelude::FluentBuilder, rgb, rgba,
};

use crate::app::state::PeeHole;

use crate::{
    app::state::Page,
    components::{
        context_menu::context_menu, text_edit_modal::text_edit_modal, top_dragbar::drag_bar,
    },
    views::{home::home_page, settings::settings_page},
};

impl Render for PeeHole {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.current_page == Page::Home {
            self.load_pending_previews(cx);
        }
        let text_edit_input = self.text_edit_input.clone();
        let menu_state = self.context_menu.clone();

        div()
            .id("peehole-root")
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .bg(rgba(0x17171780))
            .text_color(rgb(0xe5e5e5))
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    this.update_pending_drag(event.position, cx);
                } else {
                    this.cancel_pending_drag();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.cancel_pending_drag();
                }),
            )
            .child(drag_bar(self.settings.is_pinned_top, cx))
            .when_some(text_edit_input, |root, input| {
                root.child(deferred(text_edit_modal(&input, cx)).with_priority(100))
            })
            .when_some(menu_state, |root, menu| {
                root.child(gpui::deferred(context_menu(&menu, window, cx)).with_priority(90))
            })
            .child(
                div()
                    .id("page-container")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_hidden()
                    .child(match self.current_page {
                        Page::Home => home_page(
                            &self.workspace,
                            &self.selection.items,
                            &self.selection.focus,
                            self.renaming_item,
                            self.rename_input.as_ref(),
                            &self.search,
                            self.search_input.as_ref(),
                            window,
                            cx,
                        )
                        .into_any_element(),

                        Page::Settings => settings_page(&self.settings, cx).into_any_element(),
                    }),
            )
            .into_any_element()
    }
}
