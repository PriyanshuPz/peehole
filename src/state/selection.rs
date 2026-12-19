use std::collections::HashSet;

use gpui::{App, FocusHandle};
use uuid::Uuid;

pub struct SelectionState {
    items: HashSet<Uuid>,
    anchor: Option<Uuid>,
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

    pub fn items(&self) -> &HashSet<Uuid> {
        &self.items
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

    pub fn anchor(&self) -> Option<Uuid> {
        self.anchor
    }

    pub fn single(&self) -> Option<Uuid> {
        if self.items.len() != 1 {
            return None;
        }

        self.items.iter().next().copied()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.anchor = None;
    }

    pub fn select_all(&mut self, ids: impl IntoIterator<Item = Uuid>) {
        self.items = ids.into_iter().collect();
        self.anchor = None;
    }

    pub fn select(&mut self, id: Uuid, visible_ids: &[Uuid], ctrl: bool, shift: bool) {
        let Some(end) = visible_ids.iter().position(|&item| item == id) else {
            return;
        };

        // Shift + Click: range selection.
        if shift {
            if let Some(anchor) = self.anchor {
                if let Some(start) = visible_ids.iter().position(|&item| item == anchor) {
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

        // Ctrl + Click: toggle selection.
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
