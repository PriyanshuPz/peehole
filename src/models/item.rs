use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub path: PathBuf,
    pub label: Option<String>,
    pub added_at: DateTime<Utc>,
}

impl Item {
    pub fn new(path: PathBuf, label: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            path,
            label: Some(label),
            added_at: Utc::now(),
        }
    }
}
