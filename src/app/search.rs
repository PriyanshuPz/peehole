use gpui::{AppContext, Context, Window};
use gpui_component::input::{InputEvent, InputState};

use crate::{app::state::PeeHole, state::search::SearchFilter};

impl PeeHole {
    pub fn init_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search.is_initialized() {
            return;
        }

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(self.search.query.clone())
                .placeholder("Search items...")
        });

        let subscription =
            cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }

                let query = input.read(cx).value().to_string();

                if this.search.query == query {
                    return;
                }

                this.search.set_query(query);
                this.reset_search_selection();

                cx.notify();
            });

        self.search.init(input, subscription);

        cx.notify();
    }

    pub fn reset_search_selection(&mut self) {
        self.selection.clear();
        self.drag.cancel();
        self.editor.clear();
        self.context_menu = None;
    }

    pub fn set_search_filter(&mut self, filter: SearchFilter, cx: &mut Context<Self>) {
        if self.search.filter == filter {
            return;
        }

        self.search.set_filter(filter);
        self.reset_search_selection();

        cx.notify();
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = &self.search.input() {
            input.update(cx, |state, cx| {
                state.focus(window, cx);
            });
        }
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.clear();

        if let Some(input) = &self.search.input() {
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }

        self.reset_search_selection();

        cx.notify();
    }
}
