use std::collections::HashMap;

use gpui::Task;
use uuid::Uuid;

use crate::models::toast::Toast;

const MAX_VISIBLE_TOASTS: usize = 3;

#[derive(Default)]
pub struct ToastState {
    items: Vec<Toast>,
    tasks: HashMap<Uuid, Task<()>>,
}

impl ToastState {
    pub fn items(&self) -> &[Toast] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn push(&mut self, toast: Toast) -> bool {
        let duplicate = self.items.iter().any(|item| {
            item.kind == toast.kind
                && item.title == toast.title
                && item.description == toast.description
                && item.persistent == toast.persistent
        });

        if duplicate {
            return false;
        }

        if self.items.len() >= MAX_VISIBLE_TOASTS {
            let removable = self.items.iter().position(|item| !item.persistent);

            if let Some(index) = removable {
                let id = self.items[index].id;

                self.dismiss(id);
            } else if !toast.persistent {
                return false;
            }
        }

        self.items.push(toast);

        true
    }

    pub fn set_task(&mut self, id: Uuid, task: Task<()>) {
        self.tasks.insert(id, task);
    }

    pub fn dismiss(&mut self, id: Uuid) {
        self.items.retain(|item| item.id != id);
        self.tasks.remove(&id);
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.tasks.clear();
    }
}
