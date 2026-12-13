use std::path::PathBuf;

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, rgba};

use crate::{
    components::top_dragbar::drag_bar,
    views::{home::home_page, settings::settings_page},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
}

pub struct PeeHole {
    pub is_pinned_top: bool,
    pub current_page: Page,
    pub items: Vec<PathBuf>,
}

impl Render for PeeHole {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgba(0x17171780))
            .child(drag_bar(self.is_pinned_top, cx))
            .child(div().flex_1().child(match self.current_page {
                Page::Home => home_page(&self.items, window, cx).into_any_element(),
                Page::Settings => settings_page(cx).into_any_element(),
            }))
    }
}
