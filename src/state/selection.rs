use std::collections::HashSet;

use gpui::{App, FocusHandle};
use uuid::Uuid;

pub struct SelectionState {
    pub items: HashSet<Uuid>,
    pub anchor: Option<Uuid>,
    pub focus: FocusHandle,
}

impl SelectionState {
    pub fn new(cx: &App) -> Self {
        Self {
            items: HashSet::new(),
            anchor: None,
            focus: cx.focus_handle(),
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.anchor = None;
    }

    pub fn contains(&self, id: &Uuid) -> bool {
        self.items.contains(id)
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn select_all(&mut self, ids: impl IntoIterator<Item = Uuid>) {
        self.items = ids.into_iter().collect();
        self.anchor = None;
    }

    pub fn select(&mut self, id: Uuid, visible_ids: &[Uuid], ctrl: bool, shift: bool) {
        if !visible_ids.contains(&id) {
            return;
        }

        if shift {
            if let Some(anchor) = self.anchor {
                let start = visible_ids.iter().position(|&item_id| item_id == anchor);

                let end = visible_ids.iter().position(|&item_id| item_id == id);

                if let (Some(start), Some(end)) = (start, end) {
                    let from = start.min(end);
                    let to = start.max(end);

                    if !ctrl {
                        self.items.clear();
                    }

                    self.items.extend(visible_ids[from..=to].iter().copied());

                    return;
                }
            }
        }

        if ctrl {
            if !self.items.remove(&id) {
                self.items.insert(id);
            }
        } else {
            self.items.clear();
            self.items.insert(id);
        }

        self.anchor = Some(id);
    }
}
