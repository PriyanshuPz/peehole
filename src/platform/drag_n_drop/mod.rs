mod data;
mod ole;
mod registration;
mod source;
mod target;

pub use registration::DropRegistration;
pub use source::{drag_files, drag_text};

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum DropContent {
    Text(String),
    Files(Vec<PathBuf>),
}
