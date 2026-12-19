use gpui::prelude::FluentBuilder;
use gpui::{
    AppContext, ClipboardItem, Context, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, Point, Render, Styled, Task, Window, deferred, div, rgb, rgba,
};
use gpui::{Entity, Subscription};
use gpui_component::input::{InputEvent, InputState, TextareaState};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use uuid::Uuid;

use crate::components::context_menu::context_menu;
use crate::components::text_edit_modal::text_edit_modal;
use crate::models::context_menu::{ContextMenuAction, ContextMenuState, ContextMenuTarget};
use crate::models::drag::PendingDrag;
use crate::models::item::{Item, ItemContent, ItemPreview};
use crate::models::search::{SearchFilter, SearchState};
use crate::models::settings::{Hotkey, Settings};
use crate::platform::drag_n_drop::{DropContent, DropRegistration, drag_files, drag_text};
use crate::platform::hotkey::{register_hotkey, unregister_hotkey};
use crate::platform::thumbnails::load_thumbnail;
use crate::platform::window::register_drop_target;
use crate::storage::save_settings;
use crate::{
    components::top_dragbar::drag_bar,
    models::workspace::Workspace,
    storage::save_workspace,
    views::{home::home_page, settings::settings_page},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
}

pub struct PeeHole {
    pub pending_drag: Option<PendingDrag>,

    pub is_pinned_top: bool,
    pub current_page: Page,

    pub tray_available: bool,

    pub settings: Settings,
    pub hotkey_registered: bool,
    pub settings_error: Option<String>,

    pub workspace: Workspace,
    pub selected_items: HashSet<Uuid>,
    pub selection_anchor: Option<Uuid>,
    pub editing_item: Option<Uuid>,
    pub grid_focus: FocusHandle,

    pub renaming_item: Option<Uuid>,
    pub rename_input: Option<Entity<InputState>>,
    pub rename_subscription: Option<Subscription>,
    pub rename_error: Option<String>,

    pub editing_text_item: Option<Uuid>,
    pub text_edit_input: Option<Entity<TextareaState>>,

    pub(crate) drop_registration: Option<DropRegistration>,
    pub(crate) drop_task: Option<Task<()>>,

    pub context_menu: Option<ContextMenuState>,

    pub search: SearchState,
    pub search_input: Option<Entity<InputState>>,
    pub search_subscription: Option<Subscription>,

    pub items_scroll_handle: gpui::ScrollHandle,
}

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

    pub fn init_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.is_some() {
            return;
        }

        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search items..."));

        self.search_subscription =
            Some(
                cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.search.query = input.read(cx).value().to_string();

                        this.reset_search_selection();
                        cx.notify();
                    }
                }),
            );

        self.search_input = Some(input);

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

        if !self.selected_items.contains(&id) {
            self.select_item(id, false, false);
        }

        self.start_native_drag(id, cx);

        cx.notify();
    }

    pub fn open_item_context_menu(
        &mut self,
        id: Uuid,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editing_text_item.is_some() || self.renaming_item.is_some() {
            return;
        }

        let Some(item) = self
            .workspace
            .active_session
            .items
            .iter()
            .find(|item| item.id == id)
        else {
            return;
        };

        let target = match &item.content {
            ItemContent::File { .. } => ContextMenuTarget::File(id),

            ItemContent::Text { .. } => ContextMenuTarget::Text(id),
        };

        self.cancel_pending_drag();

        // Right-clicking an unselected item selects it.
        if !self.selected_items.contains(&id) {
            self.selected_items.clear();
            self.selected_items.insert(id);
            self.selection_anchor = Some(id);
        }

        // Preserve existing multiple selection.
        let target = if self.selected_items.len() > 1 {
            ContextMenuTarget::Selection
        } else {
            target
        };

        self.context_menu = Some(ContextMenuState { target, position });

        self.grid_focus.focus(window, cx);
        cx.notify();
    }

    pub fn reset_search_selection(&mut self) {
        self.selected_items.clear();
        self.selection_anchor = None;
        self.cancel_pending_drag();
        self.clear_rename_state();
        self.context_menu = None;
    }

    pub fn set_search_filter(&mut self, filter: SearchFilter, cx: &mut Context<Self>) {
        if self.search.filter == filter {
            return;
        }

        self.search.filter = filter;
        self.reset_search_selection();

        cx.notify();
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = &self.search_input {
            input.update(cx, |state, cx| {
                state.focus(window, cx);
            });
        }
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.query.clear();

        if let Some(input) = &self.search_input {
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
            });
        }

        self.reset_search_selection();

        cx.notify();
    }

    pub fn open_workspace_context_menu(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editing_text_item.is_some() || self.renaming_item.is_some() {
            return;
        }

        self.cancel_pending_drag();

        self.context_menu = Some(ContextMenuState {
            target: ContextMenuTarget::Workspace,
            position,
        });

        self.grid_focus.focus(window, cx);
        cx.notify();
    }
    pub fn execute_context_menu_action(
        &mut self,
        action: ContextMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.context_menu.take() else {
            return;
        };

        let item_id = match menu.target {
            ContextMenuTarget::File(id) | ContextMenuTarget::Text(id) => Some(id),

            _ => None,
        };

        match action {
            ContextMenuAction::Open => {
                if let Some(id) = item_id {
                    self.open_item(id, cx);
                }
            }

            ContextMenuAction::Rename => {
                if let Some(id) = item_id {
                    self.start_rename(id, window, cx);
                }
            }

            ContextMenuAction::EditText => {
                if let Some(id) = item_id {
                    self.start_text_edit(id, window, cx);
                }
            }

            ContextMenuAction::Remove => {
                self.delete_selected();
            }

            ContextMenuAction::CopyText => {
                if let Some(id) = item_id {
                    if let Some(item) = self
                        .workspace
                        .active_session
                        .items
                        .iter()
                        .find(|item| item.id == id)
                    {
                        if let ItemContent::Text { text } = &item.content {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                        }
                    }
                }
            }

            ContextMenuAction::CopyPath => {
                if let Some(id) = item_id {
                    if let Some(item) = self
                        .workspace
                        .active_session
                        .items
                        .iter()
                        .find(|item| item.id == id)
                    {
                        if let ItemContent::File { path } = &item.content {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                path.to_string_lossy().into_owned(),
                            ));
                        }
                    }
                }
            }

            ContextMenuAction::OpenLocation => {
                if let Some(id) = item_id {
                    self.open_file_location(id);
                }
            }

            ContextMenuAction::Paste => {
                if let Some(clipboard) = cx.read_from_clipboard() {
                    if let Some(text) = clipboard.text() {
                        self.add_text(text.to_string());
                    }
                }
            }

            ContextMenuAction::SelectAll => {
                self.select_all_visible();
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
    pub fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        self.context_menu = None;
        cx.notify();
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

    pub fn change_hotkey(&mut self, hotkey: Hotkey, window: &Window, cx: &mut Context<Self>) {
        self.settings_error = None;

        let previous = self.settings.hotkey;

        if previous == hotkey {
            return;
        }

        if self.settings.hotkey_enabled {
            unregister_hotkey(window);

            if !register_hotkey(window, hotkey) {
                self.hotkey_registered = register_hotkey(window, previous);

                self.settings_error =
                    Some("Shortcut unavailable. Previous shortcut retained.".into());

                if !self.hotkey_registered {
                    self.settings_error = Some("Failed to restore the previous shortcut.".into());
                }

                cx.notify();
                return;
            }

            self.hotkey_registered = true;
        }

        self.settings.hotkey = hotkey;

        self.persist_settings();
        cx.notify();
    }

    pub fn toggle_hotkey(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.settings_error = None;

        if self.settings.hotkey_enabled {
            unregister_hotkey(window);

            self.hotkey_registered = false;
            self.settings.hotkey_enabled = false;
        } else {
            if !self.tray_available {
                self.settings_error = Some("System tray is unavailable.".into());

                cx.notify();
                return;
            }

            let registered = register_hotkey(window, self.settings.hotkey);

            if !registered {
                self.settings_error = Some("Shortcut is already in use or unavailable.".into());

                cx.notify();
                return;
            }

            self.hotkey_registered = true;
            self.settings.hotkey_enabled = true;
        }

        self.persist_settings();
        cx.notify();
    }

    pub fn persist_settings(&mut self) {
        if let Err(err) = save_settings(&self.settings) {
            self.settings_error = Some(format!("Failed to save settings: {err}"));
        }
    }

    pub fn select_item(&mut self, id: Uuid, ctrl: bool, shift: bool) {
        let ids = self.visible_item_ids();

        // Ignore items hidden by the current search or filter.
        if !ids.contains(&id) {
            return;
        }

        if shift {
            if let Some(anchor) = self.selection_anchor {
                let start = ids.iter().position(|&item_id| item_id == anchor);
                let end = ids.iter().position(|&item_id| item_id == id);

                if let (Some(start), Some(end)) = (start, end) {
                    let from = start.min(end);
                    let to = start.max(end);

                    if !ctrl {
                        self.selected_items.clear();
                    }

                    self.selected_items.extend(ids[from..=to].iter().copied());

                    return;
                }
            }
        }

        // Ctrl + Click: toggle individual selection.
        if ctrl {
            if !self.selected_items.remove(&id) {
                self.selected_items.insert(id);
            }
        } else {
            // Normal click: select a single item.
            self.selected_items.clear();
            self.selected_items.insert(id);
        }

        self.selection_anchor = Some(id);
    }

    pub fn persist(&self) {
        if let Err(err) = save_workspace(&self.workspace) {
            eprintln!("Failed to save workspace: {err}");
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

    pub fn delete_selected(&mut self) {
        if self.selected_items.is_empty() {
            return;
        }

        self.cancel_pending_drag();

        self.workspace
            .active_session
            .items
            .retain(|item| !self.selected_items.contains(&item.id));

        self.selected_items.clear();
        self.selection_anchor = None;

        self.editing_item = None;
        self.rename_input = None;
        self.rename_subscription = None;

        self.persist();
    }

    pub fn rename_label(&mut self, id: Uuid, label: String) {
        if let Some(item) = self
            .workspace
            .active_session
            .items
            .iter_mut()
            .find(|item| item.id == id)
        {
            let label = label.trim().to_owned();

            item.label = if label.is_empty() { None } else { Some(label) };
        }

        self.editing_item = None;
        self.rename_input = None;
        self.rename_subscription = None;

        self.persist();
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
                            this.grid_focus.focus(window, cx);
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

        self.grid_focus.focus(window, cx);
        cx.notify();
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
        self.selected_items = self.visible_item_ids().into_iter().collect();

        self.selection_anchor = None;
    }
    fn clear_text_edit_state(&mut self) {
        self.editing_text_item = None;
        self.text_edit_input = None;
    }

    pub fn cancel_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_text_edit_state();

        self.grid_focus.focus(window, cx);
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

    fn clear_rename_state(&mut self) {
        self.renaming_item = None;
        self.rename_input = None;
        self.rename_subscription = None;
        self.rename_error = None;
    }

    pub fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_rename_state();

        self.grid_focus.focus(window, cx);
        cx.notify();
    }

    pub fn get_drag_paths(&self, id: Uuid) -> Vec<PathBuf> {
        let is_selected = self.selected_items.contains(&id);

        self.workspace
            .active_session
            .items
            .iter()
            .filter(|item| {
                if is_selected {
                    self.selected_items.contains(&item.id)
                } else {
                    item.id == id
                }
            })
            .filter_map(|item| item.path())
            .filter(|path| path.exists())
            .cloned()
            .collect()
    }

    fn handle_drop(&mut self, content: DropContent, cx: &mut Context<Self>) {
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

    pub fn add_text(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }

        self.workspace
            .active_session
            .items
            .push(Item::new_text(text));

        self.persist();
    }
}

impl Render for PeeHole {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.current_page == Page::Home {
            self.load_pending_previews(cx);
        }
        let text_edit_input = self.text_edit_input.clone();
        let menu_state = self.context_menu.clone();

        div()
            .id("peehole-root")
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .bg(rgba(0x17171780))
            // .bg(rgb(0x181818))
            .text_color(rgb(0xe5e5e5))
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    this.update_pending_drag(event.position, cx);
                } else {
                    this.cancel_pending_drag();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.cancel_pending_drag();
                }),
            )
            .child(drag_bar(self.is_pinned_top, cx))
            .when_some(text_edit_input, |root, input| {
                root.child(deferred(text_edit_modal(&input, cx)).with_priority(100))
            })
            .when_some(menu_state, |root, menu| {
                root.child(gpui::deferred(context_menu(&menu, window, cx)).with_priority(90))
            })
            .child(
                div()
                    .id("page-container")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .overflow_hidden()
                    .child(match self.current_page {
                        Page::Home => home_page(
                            &self.workspace,
                            &self.selected_items,
                            &self.grid_focus,
                            self.renaming_item,
                            self.rename_input.as_ref(),
                            &self.search,
                            self.search_input.as_ref(),
                            &self.items_scroll_handle,
                            window,
                            cx,
                        )
                        .into_any_element(),

                        Page::Settings => settings_page(
                            &self.settings,
                            self.hotkey_registered,
                            self.settings_error.clone(),
                            cx,
                        )
                        .into_any_element(),
                    }),
            )
            .into_any_element()
    }
}
