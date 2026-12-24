use std::path::PathBuf;

use windows::Win32::System::{
    Com::IDataObject,
    Ole::{OleFlushClipboard, OleSetClipboard},
};

use crate::error::AppResult;
use crate::models::item::{Item, ItemContent};

use super::{
    data::{create_file_data_object, create_text_data_object},
    ole::OleGuard,
};

fn set_clipboard(data: &IDataObject) -> AppResult<()> {
    unsafe {
        OleSetClipboard(data)?;
        OleFlushClipboard()?;
    }

    Ok(())
}

pub fn copy_text(text: &str) -> AppResult<()> {
    let _ole = OleGuard::new()?;

    let data = create_text_data_object(text)?;

    set_clipboard(&data)?;

    tracing::debug!(text_length = text.len(), "Text copied to clipboard");

    Ok(())
}

pub fn copy_files(paths: &[PathBuf]) -> AppResult<()> {
    let _ole = OleGuard::new()?;

    let data = create_file_data_object(paths)?;

    set_clipboard(&data)?;

    tracing::debug!(file_count = paths.len(), "Files copied to clipboard");

    Ok(())
}

pub fn copy_item(item: &Item) -> AppResult<()> {
    match &item.content {
        ItemContent::Text { text } => copy_text(text),

        ItemContent::File { path } => copy_files(&[PathBuf::from(path)]),
    }
}
