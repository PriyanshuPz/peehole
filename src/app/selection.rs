use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    models::{item::Item, workspace::Workspace},
    state::search::SearchState,
};

pub fn visible_items<'a>(workspace: &'a Workspace, search: &SearchState) -> Vec<&'a Item> {
    let mut items: Vec<_> = workspace
        .active_session
        .items
        .iter()
        .filter(|item| search.matches(item))
        .collect();

    items.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| a.id.cmp(&b.id)));

    items
}

impl PeeHole {
    pub fn visible_item_ids(&self) -> Vec<Uuid> {
        visible_items(&self.workspace, &self.search)
            .into_iter()
            .map(|item| item.id)
            .collect()
    }

    pub fn select_all_visible(&mut self) {
        let ids = self.visible_item_ids();

        self.selection.select_all(ids);
    }

    pub fn select_item(&mut self, id: Uuid, ctrl: bool, shift: bool) {
        let ids = self.visible_item_ids();

        self.selection.select(id, &ids, ctrl, shift);
    }

    pub fn navigate_selection(&mut self, direction: isize, cx: &mut gpui::Context<Self>) {
        let ids = self.visible_item_ids();

        if ids.is_empty() {
            return;
        }

        let current = self
            .selection
            .single()
            .and_then(|id| ids.iter().position(|item| *item == id));

        let next = match current {
            Some(index) => (index as isize + direction).rem_euclid(ids.len() as isize) as usize,

            None if direction < 0 => ids.len() - 1,

            None => 0,
        };

        self.selection.select(ids[next], &ids, false, false);

        cx.notify();
    }
}
