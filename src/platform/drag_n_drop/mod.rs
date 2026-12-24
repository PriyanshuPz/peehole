pub mod clipboard;
mod data;
mod ole;
mod registration;
mod request;
mod source;
mod target;
pub use request::{DragRequest, WM_NATIVE_DRAG, execute_pending_drag, request_drag};

pub use registration::DropRegistration;
pub use source::{DragMode, drag_files, drag_text};

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum DropContent {
    Text(String),
    Files(Vec<PathBuf>),
}
