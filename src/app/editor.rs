use gpui::{AppContext, Context, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};
use uuid::Uuid;

use crate::{app::state::PeeHole, models::item::ItemContent};

impl PeeHole {
    pub fn start_rename(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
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

        let Some(filename) = path.file_name() else {
            return;
        };

        let filename = filename.to_string_lossy().into_owned();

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

                // Ignore events from an inactive editor.
                if !this.editor.is_renaming() || !this.editor.is_editing(id) {
                    return;
                }

                let value = input.read(cx).value().to_string();

                match this.commit_rename(id, value) {
                    Ok(()) => {
                        this.selection.focus.focus(window, cx);
                    }

                    Err(err) => {
                        this.editor.set_rename_error(err);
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

    pub fn commit_rename(&mut self, id: Uuid, filename: String) -> Result<(), String> {
        if !self.editor.is_renaming() || !self.editor.is_editing(id) {
            return Err("Rename editor is not active".into());
        }

        validate_filename(&filename)?;

        let item = self
            .workspace
            .active_session
            .items
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or("Item not found")?;

        let ItemContent::File { path } = &mut item.content else {
            return Err("Item is not a file".into());
        };

        let new_path = path.with_file_name(&filename);

        if new_path != *path {
            if new_path.exists() {
                return Err("Destination already exists".into());
            }

            std::fs::rename(&*path, &new_path)
                .map_err(|err| format!("Failed to rename file: {err}"))?;

            *path = new_path;

            item.reset_preview();
        }

        item.label = None;

        self.editor.clear();
        let _ = self.persist_workspace();

        Ok(())
    }

    pub fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_renaming() {
            return;
        }

        self.editor.clear();

        self.selection.focus.focus(window, cx);
        cx.notify();
    }
}

impl PeeHole {
    pub fn start_text_edit(&mut self, id: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        let ItemContent::Text { text } = &item.content else {
            return;
        };

        let text = text.clone();

        self.drag.cancel();
        self.editor.clear();

        let input = cx.new(|cx| TextareaState::new(window, cx).rows(12).default_value(text));

        self.editor.start_text(id, input.clone());

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    pub fn save_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.text() else {
            return;
        };

        let id = editor.id;
        let value = editor.input.read(cx).value().to_string();

        let item = self
            .workspace
            .active_session
            .items
            .iter_mut()
            .find(|item| item.id == id);

        let changed = match item {
            Some(item) => match &mut item.content {
                ItemContent::Text { text } => {
                    if *text != value {
                        *text = value;
                        true
                    } else {
                        false
                    }
                }

                _ => false,
            },

            None => false,
        };

        self.editor.clear();

        if changed {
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

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    pub fn cancel_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_editing_text() {
            return;
        }

        self.editor.clear();

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    pub fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editor.is_active() {
            return;
        }

        self.editor.clear();

        self.selection.focus.focus(window, cx);
        cx.notify();
    }
}

fn validate_filename(filename: &str) -> Result<(), String> {
    if filename.trim().is_empty()
        || filename == "."
        || filename == ".."
        || filename.ends_with('.')
        || filename.ends_with(' ')
    {
        return Err("Invalid filename".into());
    }

    if filename.chars().any(|ch| {
        ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
    }) {
        return Err("Filename contains invalid characters".into());
    }

    // Windows reserved device names.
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
        return Err("Filename is reserved by Windows".into());
    }

    Ok(())
}
