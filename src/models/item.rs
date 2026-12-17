use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::item_kind::ItemKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemContent {
    File { path: PathBuf },
    Text { text: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub content: ItemContent,
    pub label: Option<String>,
    pub added_at: DateTime<Utc>,
}

impl Item {
    pub fn new_file(path: PathBuf) -> Self {
        Self {
            id: Uuid::new_v4(),
            content: ItemContent::File { path },
            label: None,
            added_at: Utc::now(),
        }
    }

    pub fn new_text(text: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            content: ItemContent::Text { text },
            label: None,
            added_at: Utc::now(),
        }
    }

    pub fn path(&self) -> Option<&PathBuf> {
        match &self.content {
            ItemContent::File { path } => Some(path),
            _ => None,
        }
    }

    pub fn kind(&self) -> ItemKind {
        match &self.content {
            ItemContent::Text { .. } => ItemKind::Text,

            ItemContent::File { path } => {
                if path.is_dir() {
                    return ItemKind::Folder;
                }

                let ext = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();

                match ext.as_str() {
                    "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg" | "heic" => {
                        ItemKind::Image
                    }

                    "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" => ItemKind::Video,

                    "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" => ItemKind::Audio,

                    "pdf" | "doc" | "docx" | "txt" | "md" | "pptx" | "xlsx" | "odt" => {
                        ItemKind::Document
                    }

                    _ => ItemKind::File,
                }
            }
        }
    }

    pub fn display_label(&self) -> String {
        if let Some(label) = &self.label {
            return label.clone();
        }

        match &self.content {
            ItemContent::File { path } => path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),

            ItemContent::Text { .. } => "Text snippet".to_owned(),
        }
    }
}
