use gpui::{
    App, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    WeakEntity, Window, div,
};

use crate::{
    app::state::PeeHole,
    components::quick_look::quick_look_content,
    models::{appearance::AppTheme, item::Item},
    theme::PeeholeTheme,
};

pub struct QuickLook {
    pub item: Item,
    pub focus: FocusHandle,
    pub owner: WeakEntity<PeeHole>,
}

impl QuickLook {
    pub fn new(item: Item, owner: WeakEntity<PeeHole>, cx: &App) -> Self {
        Self {
            item,
            owner,
            focus: cx.focus_handle(),
        }
    }

    fn navigate(&mut self, direction: isize, cx: &mut Context<Self>) {
        let current = self.item.id;

        let result = self.owner.update(cx, |owner, cx| {
            let ids = owner.visible_item_ids();

            let index = ids.iter().position(|id| *id == current)?;

            let next = index.checked_add_signed(direction)?;
            let id = *ids.get(next)?;

            let item = owner
                .workspace
                .active_session
                .items
                .iter()
                .find(|item| item.id == id)?
                .clone();

            owner.selection.select(id, &ids, false, false);

            cx.notify();

            Some(item)
        });

        if let Ok(Some(item)) = result {
            self.item = item;
            cx.notify();
        }
    }
}

impl Render for QuickLook {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = PeeholeTheme::global(cx);
        let colors = theme.colors;
        let is_dark = theme.resolved_theme != AppTheme::Light;

        div()
            .id("quick-look-root")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.background)
            .text_color(colors.foreground)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "space" | "escape" => {
                        if !event.is_held {
                            window.remove_window();
                        }
                    }

                    "left" => {
                        this.navigate(-1, cx);
                    }

                    "right" => {
                        this.navigate(1, cx);
                    }

                    _ => return,
                }

                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .p_3()
                    .child(quick_look_content(&self.item, colors, is_dark)),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_t_1()
                    .border_color(colors.border)
                    .py_2()
                    .text_xs()
                    .text_color(colors.foreground_muted)
                    .child("← → to navigate · Space / Esc to close"),
            )
    }
}
