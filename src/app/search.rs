use gpui::{AppContext, Context, Window};
use gpui_component::input::{InputEvent, InputState};

use crate::{app::state::PeeHole, models::search::SearchFilter};

impl PeeHole {
    pub fn init_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.is_some() {
            return;
        }

        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search items..."));

        self.search_subscription =
            Some(
                cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.search.query = input.read(cx).value().to_string();

                        this.reset_search_selection();
                        cx.notify();
                    }
                }),
            );

        self.search_input = Some(input);

        cx.notify();
    }

    pub fn reset_search_selection(&mut self) {
        self.selection.clear();
        self.cancel_pending_drag();
        self.clear_rename_state();
        self.context_menu = None;
    }

    pub fn set_search_filter(&mut self, filter: SearchFilter, cx: &mut Context<Self>) {
        if self.search.filter == filter {
            return;
        }

        self.search.filter = filter;
        self.reset_search_selection();

        cx.notify();
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = &self.search_input {
            input.update(cx, |state, cx| {
                state.focus(window, cx);
            });
        }
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.query.clear();

        if let Some(input) = &self.search_input {
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }

        self.reset_search_selection();

        cx.notify();
    }
}
