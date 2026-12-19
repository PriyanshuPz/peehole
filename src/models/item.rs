use std::{path::PathBuf, sync::Arc};

use chrono::{DateTime, Utc};
use gpui::{AnyElement, IntoElement, ObjectFit, RenderImage, Styled, StyledImage, img};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    components::item_icon_mapper::item_icon, models::item_kind::ItemKind,
    theme::colors::ThemeColors,
};

#[derive(Clone, Default)]
pub enum ItemPreview {
    #[default]
    Pending,
    Loading,
    Thumbnail(Arc<RenderImage>),
    Icon,
}

impl std::fmt::Debug for ItemPreview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => f.write_str("Pending"),
            Self::Loading => f.write_str("Loading"),
            Self::Thumbnail(_) => f.write_str("Thumbnail"),
            Self::Icon => f.write_str("Icon"),
        }
    }
}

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

    #[serde(skip)]
    pub preview: ItemPreview,
}

impl Item {
    pub fn new_file(path: PathBuf) -> Self {
        Self {
            id: Uuid::new_v4(),
            content: ItemContent::File { path },
            label: None,
            added_at: Utc::now(),
            preview: ItemPreview::Pending,
        }
    }

    pub fn new_text(text: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            content: ItemContent::Text { text },
            label: None,
            added_at: Utc::now(),
            preview: ItemPreview::Icon,
        }
    }

    pub fn path(&self) -> Option<&PathBuf> {
        match &self.content {
            ItemContent::File { path } => Some(path),
            _ => None,
        }
    }

    pub fn thumbnail(&self, colors: ThemeColors, is_dark: bool) -> AnyElement {
        match &self.preview {
            ItemPreview::Thumbnail(image) => img(image.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .rounded_md()
                .into_any_element(),

            _ => match &self.content {
                ItemContent::File { path } => item_icon(path, colors, is_dark).into_any_element(),
                ItemContent::Text { .. } => gpui::svg()
                    .path("icons/file-text.svg")
                    .size_12()
                    .into_any_element(),
            },
        }
    }

    pub fn reset_preview(&mut self) {
        self.preview = match &self.content {
            ItemContent::File { .. } => ItemPreview::Pending,
            ItemContent::Text { .. } => ItemPreview::Icon,
        };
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
