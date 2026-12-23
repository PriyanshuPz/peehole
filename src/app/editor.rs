use std::{fs, io::ErrorKind};

use gpui::{AppContext, Context, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};
use uuid::Uuid;

use crate::{
    app::state::PeeHole,
    error::{AppError, AppResult},
    models::item::ItemContent,
};

// File renaming
impl PeeHole {
    fn rename_filename(&self, id: Uuid) -> AppResult<String> {
        let item = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or(AppError::NotFound)?;

        let ItemContent::File { path } = &item.content else {
            return Err(AppError::NotFileItem);
        };

        let filename = path.file_name().ok_or(AppError::InvalidFilename)?;

        Ok(filename.to_string_lossy().into_owned())
    }

    pub fn start_rename(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let filename = match self.rename_filename(id) {
            Ok(filename) => filename,

            Err(error) => {
                self.handle_error_with_title(
                    "editor.rename.start",
                    "Failed to open rename editor",
                    &error,
                    cx,
                );

                return;
            }
        };

        self.drag.cancel();
        self.editor.clear();

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(filename)
                .placeholder("Enter filename")
        });

        let subscription = cx.subscribe_in(
            &input,
            window,
            move |this, input, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::PressEnter { .. }) {
                    return;
                }

                // Ignore events from inactive editors.
                if !this.editor.is_renaming() || !this.editor.is_editing(id) {
                    return;
                }

                let value = input.read(cx).value().to_string();

                match this.commit_rename(id, value) {
                    Ok(()) => {
                        this.editor.clear();

                        this.persist_workspace_or_notify(cx);

                        this.selection.focus.focus(window, cx);
                    }

                    Err(error) => {
                        this.handle_error_with_title(
                            "editor.rename.commit",
                            "Failed to rename item",
                            &error,
                            cx,
                        );
                    }
                }

                cx.notify();
            },
        );

        self.editor.start_rename(id, input.clone(), subscription);

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    pub fn commit_rename(&mut self, id: Uuid, filename: String) -> AppResult<()> {
        if !self.editor.is_renaming() || !self.editor.is_editing(id) {
            return Err(AppError::EditorInactive);
        }

        validate_filename(&filename)?;

        let item = self
            .workspace
            .active_session
            .items
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or(AppError::NotFound)?;

        let ItemContent::File { path } = &mut item.content else {
            return Err(AppError::NotFileItem);
        };

        let new_path = path.with_file_name(&filename);

        if new_path != *path {
            // Check the destination without following symlinks.
            match fs::symlink_metadata(&new_path) {
                Ok(_) => {
                    return Err(AppError::RenameDestinationExists);
                }

                Err(error) if error.kind() == ErrorKind::NotFound => {}

                Err(error) => {
                    return Err(error.into());
                }
            }

            fs::rename(&*path, &new_path)?;

            *path = new_path;

            item.reset_preview();

            tracing::debug!(
                item_id = %id,
                "Workspace file renamed"
            );
        }

        item.label = None;

        Ok(())
    }

    pub fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_renaming() {
            return;
        }

        self.cancel_edit(window, cx);
    }
}

// Text editing
impl PeeHole {
    fn editable_text(&self, id: Uuid) -> AppResult<String> {
        let item = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or(AppError::NotFound)?;

        let ItemContent::Text { text } = &item.content else {
            return Err(AppError::NotTextItem);
        };

        Ok(text.clone())
    }

    pub fn start_text_edit(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let text = match self.editable_text(id) {
            Ok(text) => text,

            Err(error) => {
                self.handle_error_with_title(
                    "editor.text.start",
                    "Failed to open text editor",
                    &error,
                    cx,
                );

                return;
            }
        };

        self.drag.cancel();
        self.editor.clear();

        let input = cx.new(|cx| TextareaState::new(window, cx).rows(12).default_value(text));

        self.editor.start_text(id, input.clone());

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    fn commit_text_edit(&mut self, id: Uuid, value: String) -> AppResult<()> {
        if !self.editor.is_editing_text() || !self.editor.is_editing(id) {
            return Err(AppError::EditorInactive);
        }

        let index = self
            .workspace
            .active_session
            .items
            .iter()
            .position(|item| item.id == id)
            .ok_or(AppError::NotFound)?;

        let item = &mut self.workspace.active_session.items[index];

        let ItemContent::Text { text } = &mut item.content else {
            return Err(AppError::NotTextItem);
        };

        if *text == value {
            return Ok(());
        }

        let text_length = value.len();

        // Retain the previous value for rollback.
        let previous = std::mem::replace(text, value);

        if let Err(error) = self.persist_workspace() {
            let item = &mut self.workspace.active_session.items[index];

            if let ItemContent::Text { text } = &mut item.content {
                *text = previous;
            }

            tracing::debug!(
                item_id = %id,
                "Text edit rolled back after persistence failure"
            );

            return Err(error);
        }

        tracing::debug!(
            item_id = %id,
            text_length,
            "Workspace text updated"
        );

        Ok(())
    }

    pub fn save_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.text() else {
            return;
        };

        let id = editor.id;
        let value = editor.input.read(cx).value().to_string();

        match self.commit_text_edit(id, value) {
            Ok(()) => {
                self.editor.clear();

                self.selection.focus.focus(window, cx);
            }

            Err(error) => {
                self.handle_error_with_title("editor.text.save", "Failed to save text", &error, cx);
            }
        }

        cx.notify();
    }

    pub fn cancel_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_editing_text() {
            return;
        }

        self.cancel_edit(window, cx);
    }

    pub fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_active() {
            return;
        }

        self.editor.clear();

        self.selection.focus.focus(window, cx);

        tracing::trace!("Workspace editor closed");

        cx.notify();
    }
}

fn validate_filename(filename: &str) -> AppResult<()> {
    if filename.trim().is_empty()
        || filename == "."
        || filename == ".."
        || filename.ends_with('.')
        || filename.ends_with(' ')
    {
        return Err(AppError::InvalidFilename);
    }

    if filename.chars().any(|ch| {
        ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
    }) {
        return Err(AppError::InvalidFilenameCharacters);
    }

    // Common Windows filesystem component length limit.
    if filename.encode_utf16().count() > 255 {
        return Err(AppError::FilenameTooLong);
    }

    let stem = filename
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();

    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(*prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });

    if reserved {
        return Err(AppError::ReservedFilename);
    }

    Ok(())
}
