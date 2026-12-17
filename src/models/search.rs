use crate::models::item::{Item, ItemContent};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchFilter {
    #[default]
    All,
    Files,
    Text,
}

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub filter: SearchFilter,
}

impl SearchState {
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

    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty() || self.filter != SearchFilter::All
    }
}
