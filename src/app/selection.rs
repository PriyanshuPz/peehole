use uuid::Uuid;

use crate::app::state::PeeHole;

impl PeeHole {
    pub fn visible_item_ids(&self) -> Vec<Uuid> {
        let mut items: Vec<_> = self
            .workspace
            .active_session
            .items
            .iter()
            .filter(|item| self.search.matches(item))
            .collect();

        items.sort_by(|a, b| b.added_at.cmp(&a.added_at));

        items.into_iter().map(|item| item.id).collect()
    }

    pub fn select_all_visible(&mut self) {
        let ids = self.visible_item_ids();

        self.selection.select_all(ids);
    }

    pub fn select_item(&mut self, id: Uuid, ctrl: bool, shift: bool) {
        let ids = self.visible_item_ids();

        self.selection.select(id, &ids, ctrl, shift);
    }
}
