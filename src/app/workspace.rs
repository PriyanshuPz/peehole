use std::{fs, path::PathBuf, process::Command};

use gpui::Context;
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    error::{AppError, AppResult, report_error},
    models::item::{Item, ItemContent, ItemPreview},
    platform::thumbnails::load_thumbnail,
    storage::save_workspace,
};

impl PeeHole {
    pub(super) fn add_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let items = &mut self.workspace.active_session.items;
        let mut added = 0;

        for path in paths {
            let exists = items.iter().any(|item| item.path() == Some(&path));

            if !exists {
                items.push(Item::new_file(path));
                added += 1;
            }
        }

        if added == 0 {
            return;
        }

        tracing::debug!(file_count = added, "Files added to workspace");
        if let Err(error) = self.persist_workspace() {
            self.handle_error_with_title("workspace.save", "Failed to save workspace", &error, cx);

            return;
        }
        cx.notify();
    }

    pub(super) fn add_text(&mut self, text: String, cx: &mut Context<Self>) {
        if text.trim().is_empty() {
            return;
        }

        let text_length = text.len();

        self.workspace
            .active_session
            .items
            .push(Item::new_text(text));

        tracing::debug!(text_length, "Text added to workspace");

        if let Err(error) = self.persist_workspace() {
            self.handle_error_with_title("workspace.save", "Failed to save workspace", &error, cx);

            return;
        }
        cx.notify();
    }

    pub fn delete_selected(&mut self, cx: &mut Context<Self>) {
        if self.selection.is_empty() {
            return;
        }

        self.drag.cancel();

        if let Some(id) = self.editor.item_id() {
            if self.selection.contains(&id) {
                self.editor.clear();
            }
        }

        let items = &mut self.workspace.active_session.items;
        let previous_count = items.len();

        items.retain(|item| !self.selection.contains(&item.id));

        let removed = previous_count - items.len();

        self.selection.clear();

        if removed > 0 {
            tracing::debug!(item_count = removed, "Items removed from workspace");

            if let Err(error) = self.persist_workspace() {
                self.handle_error_with_title(
                    "workspace.save",
                    "Failed to save workspace",
                    &error,
                    cx,
                );

                return;
            }
        }

        cx.notify();
    }

    fn find_item(&self, id: Uuid) -> AppResult<&Item> {
        self.workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or(AppError::NotFound)
    }

    fn try_open_file_location(&self, id: Uuid) -> AppResult<()> {
        let item = self.find_item(id)?;

        let ItemContent::File { path } = &item.content else {
            return Err(AppError::NotFileItem);
        };

        if !path.try_exists()? {
            return Err(AppError::FileMissing);
        }

        Command::new("explorer.exe")
            .arg("/select,")
            .arg(path)
            .spawn()?;

        tracing::debug!(
            item_id = %id,
            "File location requested"
        );

        Ok(())
    }

    pub fn open_file_location(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if let Err(error) = self.try_open_file_location(id) {
            self.handle_error_with_title(
                "workspace.open_location",
                "Failed to open file location",
                &error,
                cx,
            );
        }
    }

    fn try_open_item(&self, id: Uuid) -> AppResult<()> {
        let item = self.find_item(id)?;

        match &item.content {
            ItemContent::File { path } => {
                if !path.try_exists()? {
                    return Err(AppError::FileMissing);
                }

                open::that_detached(path)?;
            }

            ItemContent::Text { text } => {
                let path = std::env::temp_dir().join(format!("peehole-{id}.txt"));

                fs::write(&path, text)?;
                open::that_detached(&path)?;
            }
        }

        tracing::debug!(
            item_id = %id,
            "Item open requested"
        );

        Ok(())
    }

    pub fn open_item(&mut self, id: Uuid, cx: &mut Context<Self>) {
        if let Err(error) = self.try_open_item(id) {
            self.handle_error_with_title("workspace.open_item", "Failed to open item", &error, cx);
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

        if !pending.is_empty() {
            tracing::trace!(item_count = pending.len(), "Loading pending thumbnails");
        }

        for (id, path) in pending {
            cx.spawn(async move |this, cx| {
                let thumbnail_path = path.clone();

                let thumbnail = cx
                    .background_executor()
                    .spawn(async move { load_thumbnail(&thumbnail_path, 256) })
                    .await;

                let result = this.update(cx, |this, cx| {
                    let Some(item) = this
                        .workspace
                        .active_session
                        .items
                        .iter_mut()
                        .find(|item| item.id == id)
                    else {
                        return;
                    };

                    // Ignore stale results after a rename.
                    if item.path() != Some(&path) {
                        return;
                    }

                    if !matches!(&item.preview, ItemPreview::Loading) {
                        return;
                    }

                    item.preview = match thumbnail {
                        Ok(Some(image)) => {
                            tracing::trace!(
                                item_id = %id,
                                "Thumbnail loaded"
                            );

                            ItemPreview::Thumbnail(image)
                        }

                        Ok(None) => {
                            tracing::trace!(
                                item_id = %id,
                                "Using fallback item icon"
                            );

                            ItemPreview::Icon
                        }

                        Err(error) => {
                            report_error("thumbnail.load", &error);

                            ItemPreview::Icon
                        }
                    };

                    cx.notify();
                });

                if result.is_err() {
                    tracing::trace!(
                        item_id = %id,
                        "Thumbnail result discarded"
                    );
                }
            })
            .detach();
        }
    }

    pub fn persist_workspace(&self) -> AppResult<()> {
        save_workspace(&self.workspace)?;

        tracing::debug!(
            item_count = self.workspace.active_session.items.len(),
            "Workspace saved"
        );

        Ok(())
    }

    pub(super) fn persist_workspace_or_notify(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = self.persist_workspace() {
            self.handle_error_with_title("workspace.save", "Failed to save workspace", &error, cx);
        }
    }
}
