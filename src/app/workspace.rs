use crate::app::state::PeeHole;
use gpui::{AppContext, Context, Pixels, Point, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};
use std::{fs, path::PathBuf, sync::mpsc, time::Duration};
use uuid::Uuid;

use crate::{
    models::{
        drag::PendingDrag,
        item::{Item, ItemContent, ItemPreview},
    },
    platform::{
        drag_n_drop::{DropContent, drag_files, drag_text},
        thumbnails::load_thumbnail,
        window::register_drop_target,
    },
    storage::save_workspace,
};

impl PeeHole {
    pub fn init_drop_target(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.drop_registration.is_some() {
            return;
        }

        let (sender, receiver) = mpsc::channel::<DropContent>();

        let registration = register_drop_target(window, move |content| {
            if let Err(err) = sender.send(content) {
                eprintln!("Failed to deliver drop: {err}");
            }
        });

        match registration {
            Ok(registration) => {
                self.drop_registration = Some(registration);
            }

            Err(err) => {
                eprintln!("Failed to register drop target: {err}");
                return;
            }
        }

        self.drop_task = Some(cx.spawn(async move |this, cx| {
            loop {
                loop {
                    match receiver.try_recv() {
                        Ok(content) => {
                            let result = this.update(cx, |this, cx| {
                                this.handle_drop(content, cx);
                            });

                            if result.is_err() {
                                return;
                            }
                        }

                        Err(mpsc::TryRecvError::Empty) => {
                            break;
                        }

                        Err(mpsc::TryRecvError::Disconnected) => {
                            return;
                        }
                    }
                }

                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
            }
        }));
    }

    fn add_files(&mut self, paths: Vec<PathBuf>) {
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

    fn add_text(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }

        self.workspace
            .active_session
            .items
            .push(Item::new_text(text));

        self.persist();
    }

    fn get_drag_paths(&self, id: Uuid) -> Vec<PathBuf> {
        let is_selected = self.selection.items.contains(&id);

        self.workspace
            .active_session
            .items
            .iter()
            .filter(|item| {
                if is_selected {
                    self.selection.items.contains(&item.id)
                } else {
                    item.id == id
                }
            })
            .filter_map(|item| item.path())
            .filter(|path| path.exists())
            .cloned()
            .collect()
    }

    fn start_native_drag(&self, id: Uuid, cx: &mut Context<Self>) {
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
            ItemContent::File { .. } => {
                let paths = self.get_drag_paths(id);

                if paths.is_empty() {
                    return;
                }

                cx.defer(move |_| {
                    if let Err(err) = drag_files(&paths) {
                        eprintln!("File drag failed: {err}");
                    }
                });
            }

            ItemContent::Text { text } => {
                let text = text.clone();

                cx.defer(move |_| {
                    if let Err(err) = drag_text(&text) {
                        eprintln!("Text drag failed: {err}");
                    }
                });
            }
        }
    }

    pub fn begin_pending_drag(&mut self, id: Uuid, position: Point<Pixels>) {
        self.pending_drag = None;

        if self.editing_item.is_some() {
            return;
        }

        self.pending_drag = Some(PendingDrag::new(id, position));
    }

    pub fn cancel_pending_drag(&mut self) {
        self.pending_drag = None;
    }

    pub fn update_pending_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_drag else {
            return;
        };

        if !pending.threshold_reached(position) {
            return;
        }

        // Consume the pending drag before starting Windows OLE.
        self.pending_drag = None;

        if self.editing_item.is_some() {
            return;
        }

        let id = pending.item_id;

        if !self.selection.items.contains(&id) {
            self.select_item(id, false, false);
        }

        self.start_native_drag(id, cx);

        cx.notify();
    }

    pub fn handle_drop(&mut self, content: DropContent, cx: &mut Context<Self>) {
        match content {
            DropContent::Text(text) => {
                self.add_text(text);
            }

            DropContent::Files(paths) => {
                self.add_files(paths);
            }
        }

        cx.notify();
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

    pub fn visible_item_ids(&self) -> Vec<Uuid> {
        self.workspace
            .active_session
            .items
            .iter()
            .filter(|item| self.search.matches(item))
            .map(|item| item.id)
            .collect()
    }

    pub fn select_all_visible(&mut self) {
        self.selection.items = self.visible_item_ids().into_iter().collect();
        self.selection.anchor = None;
    }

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

        self.cancel_pending_drag();
        self.clear_rename_state();

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(filename)
                .placeholder("Enter filename")
        });

        self.rename_subscription = Some(cx.subscribe_in(
            &input,
            window,
            move |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let value = input.read(cx).value().to_string();

                    match this.commit_rename(id, value) {
                        Ok(()) => {
                            this.selection.focus.focus(window, cx);
                        }

                        Err(err) => {
                            this.rename_error = Some(err);
                        }
                    }

                    cx.notify();
                }
            },
        ));

        self.renaming_item = Some(id);
        self.rename_input = Some(input.clone());

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    pub fn commit_rename(&mut self, id: Uuid, filename: String) -> Result<(), String> {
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

        let new_path = path.with_file_name(&filename);

        if new_path != *path {
            if new_path.exists() {
                return Err("Destination already exists".into());
            }

            std::fs::rename(&*path, &new_path)
                .map_err(|err| format!("Failed to rename file: {}", err))?;

            *path = new_path;
            item.reset_preview();
        }

        item.label = None;

        self.clear_rename_state();
        self.persist();

        Ok(())
    }

    pub fn clear_rename_state(&mut self) {
        self.renaming_item = None;
        self.rename_input = None;
        self.rename_subscription = None;
        self.rename_error = None;
    }

    pub fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_rename_state();

        self.selection.focus.focus(window, cx);
        cx.notify();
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

    pub fn select_item(&mut self, id: Uuid, ctrl: bool, shift: bool) {
        let ids = self.visible_item_ids();

        // Ignore items hidden by the current search or filter.
        if !ids.contains(&id) {
            return;
        }

        if shift {
            if let Some(anchor) = self.selection.anchor {
                let start = ids.iter().position(|&item_id| item_id == anchor);
                let end = ids.iter().position(|&item_id| item_id == id);

                if let (Some(start), Some(end)) = (start, end) {
                    let from = start.min(end);
                    let to = start.max(end);

                    if !ctrl {
                        self.selection.items.clear();
                    }

                    self.selection.items.extend(ids[from..=to].iter().copied());

                    return;
                }
            }
        }

        // Ctrl + Click: toggle individual selection.
        if ctrl {
            if !self.selection.items.remove(&id) {
                self.selection.items.insert(id);
            }
        } else {
            // Normal click: select a single item.
            self.selection.items.clear();
            self.selection.items.insert(id);
        }

        self.selection.anchor = Some(id);
    }

    pub fn delete_selected(&mut self) {
        if self.selection.items.is_empty() {
            return;
        }

        self.cancel_pending_drag();

        self.workspace
            .active_session
            .items
            .retain(|item| !self.selection.items.contains(&item.id));

        self.selection.clear();

        self.editing_item = None;
        self.rename_input = None;
        self.rename_subscription = None;

        self.persist();
    }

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

        self.cancel_pending_drag();
        self.clear_rename_state();
        self.clear_text_edit_state();

        let input = cx.new(|cx| TextareaState::new(window, cx).rows(12).default_value(text));
        self.editing_text_item = Some(id);
        self.text_edit_input = Some(input.clone());

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    pub fn save_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.editing_text_item else {
            return;
        };

        let Some(input) = &self.text_edit_input else {
            return;
        };

        let value = input.read(cx).value().to_string();

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter_mut()
            .find(|item| item.id == id)
        else {
            return;
        };

        let ItemContent::Text { text } = &mut item.content else {
            return;
        };

        *text = value;

        self.clear_text_edit_state();
        self.persist();

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    fn clear_text_edit_state(&mut self) {
        self.editing_text_item = None;
        self.text_edit_input = None;
    }

    pub fn cancel_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_text_edit_state();

        self.selection.focus.focus(window, cx);
        cx.notify();
    }

    pub fn persist(&self) {
        if let Err(err) = save_workspace(&self.workspace) {
            eprintln!("Failed to save workspace: {err}");
        }
    }
}
