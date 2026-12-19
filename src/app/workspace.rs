use crate::app::state::PeeHole;
use gpui::Context;
use std::{fs, path::PathBuf};
use uuid::Uuid;

use crate::{
    models::item::{Item, ItemContent, ItemPreview},
    platform::thumbnails::load_thumbnail,
    storage::save_workspace,
};

impl PeeHole {
    pub(super) fn add_files(&mut self, paths: Vec<PathBuf>) {
        let items = &mut self.workspace.active_session.items;
        let mut changed = false;

        for path in paths {
            let exists = items.iter().any(|item| item.path() == Some(&path));

            if !exists {
                items.push(Item::new_file(path));
                changed = true;
            }
        }

        if changed {
            self.persist();
        }
    }

    pub(super) fn add_text(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }

        self.workspace
            .active_session
            .items
            .push(Item::new_text(text));

        self.persist();
    }

    pub fn delete_selected(&mut self) {
        if self.selection.is_empty() {
            return;
        }

        self.drag.cancel();

        // Close the editor if its item is being removed.
        if let Some(id) = self.editor.item_id() {
            if self.selection.contains(&id) {
                self.editor.clear();
            }
        }

        self.workspace
            .active_session
            .items
            .retain(|item| !self.selection.contains(&item.id));

        self.selection.clear();

        self.persist();
    }

    pub fn open_file_location(&self, id: Uuid) {
        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        let ItemContent::File { path } = &item.content else {
            return;
        };

        if !path.exists() {
            return;
        }

        if let Err(err) = std::process::Command::new("explorer.exe")
            .arg("/select,")
            .arg(path)
            .spawn()
        {
            eprintln!("Failed to open file location: {err}");
        }
    }

    pub fn open_item(&self, id: Uuid, _cx: &mut Context<Self>) {
        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        match &item.content {
            ItemContent::File { path } => {
                if let Err(err) = open::that_detached(path) {
                    eprintln!("Failed to open item: {err}");
                }
            }

            ItemContent::Text { text } => {
                let path = std::env::temp_dir().join(format!("peehole-{id}.txt"));
                match fs::write(&path, &text) {
                    Ok(_) => {
                        if let Err(err) = open::that_detached(path) {
                            eprintln!("Failed to open item: {err}");
                        }
                    }
                    Err(err) => {
                        eprintln!("Failed to write text: {err}");
                    }
                }
            }
        }
    }

    pub fn load_pending_previews(&mut self, cx: &mut Context<Self>) {
        let mut pending = Vec::new();

        for item in &mut self.workspace.active_session.items {
            if !matches!(&item.preview, ItemPreview::Pending) {
                continue;
            }

            let Some(path) = item.path().cloned() else {
                item.preview = ItemPreview::Icon;
                continue;
            };

            item.preview = ItemPreview::Loading;

            pending.push((item.id, path));
        }

        for (id, path) in pending {
            cx.spawn(async move |this, cx| {
                let thumbnail_path = path.clone();

                let thumbnail = cx
                    .background_executor()
                    .spawn(async move { load_thumbnail(&thumbnail_path, 256) })
                    .await;

                let _ = this.update(cx, |this, cx| {
                    let Some(item) = this
                        .workspace
                        .active_session
                        .items
                        .iter_mut()
                        .find(|item| item.id == id)
                    else {
                        return;
                    };

                    // Ignore results for files that were renamed.
                    if item.path() != Some(&path) {
                        return;
                    }

                    if !matches!(&item.preview, ItemPreview::Loading) {
                        return;
                    }

                    item.preview = match thumbnail {
                        Some(image) => ItemPreview::Thumbnail(image),
                        None => ItemPreview::Icon,
                    };

                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(super) fn persist(&self) {
        if let Err(err) = save_workspace(&self.workspace) {
            eprintln!("Failed to save workspace: {err}");
        }
    }
}
