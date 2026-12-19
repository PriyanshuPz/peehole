use gpui::{Entity, Subscription};
use gpui_component::input::InputState;

use crate::models::item::{Item, ItemContent};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchFilter {
    #[default]
    All,
    Files,
    Text,
}

#[derive(Default)]
pub struct SearchState {
    pub query: String,
    pub filter: SearchFilter,

    input: Option<Entity<InputState>>,
    subscription: Option<Subscription>,
}

impl SearchState {
    pub fn init(&mut self, input: Entity<InputState>, subscription: Subscription) {
        self.input = Some(input);
        self.subscription = Some(subscription);
    }

    pub fn input(&self) -> Option<&Entity<InputState>> {
        self.input.as_ref()
    }

    pub fn is_initialized(&self) -> bool {
        self.input.is_some()
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
    }

    pub fn set_filter(&mut self, filter: SearchFilter) {
        self.filter = filter;
    }

    pub fn clear(&mut self) {
        self.query.clear();
    }

    pub fn reset(&mut self) {
        self.query.clear();
        self.filter = SearchFilter::All;
    }

    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty() || self.filter != SearchFilter::All
    }

    pub fn matches(&self, item: &Item) -> bool {
        let matches_filter = match self.filter {
            SearchFilter::All => true,

            SearchFilter::Files => {
                matches!(&item.content, ItemContent::File { .. })
            }

            SearchFilter::Text => {
                matches!(&item.content, ItemContent::Text { .. })
            }
        };

        if !matches_filter {
            return false;
        }

        let query = self.query.trim().to_lowercase();

        if query.is_empty() {
            return true;
        }

        match &item.content {
            ItemContent::File { path } => path
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase().contains(&query))
                .unwrap_or(false),

            ItemContent::Text { text } => text.to_lowercase().contains(&query),
        }
    }
}
