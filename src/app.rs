use gpui::{
    AppContext, ClipboardItem, Context, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Task, Window, div, rgba,
};
use gpui::{Entity, Subscription};
use gpui_component::input::{InputEvent, InputState};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use uuid::Uuid;

use crate::models::item::{Item, ItemContent};
use crate::models::settings::{Hotkey, Settings};
use crate::platform::drag_n_drop::{DropContent, DropRegistration};
use crate::platform::hotkey::{register_hotkey, unregister_hotkey};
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

    pub rename_input: Option<Entity<InputState>>,
    pub rename_subscription: Option<Subscription>,

    // TODO!
    pub(crate) drop_registration: Option<DropRegistration>,
    pub(crate) drop_task: Option<Task<()>>,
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
        if shift {
            let items = &self.workspace.active_session.items;

            let start = items
                .iter()
                .position(|item| Some(item.id) == self.selection_anchor);

            let end = items.iter().position(|item| item.id == id);

            if let (Some(a), Some(b)) = (start, end) {
                if !ctrl {
                    self.selected_items.clear();
                }

                for item in &items[a.min(b)..=a.max(b)] {
                    self.selected_items.insert(item.id);
                }

                return;
            }
        }

        if ctrl {
            if !self.selected_items.remove(&id) {
                self.selected_items.insert(id);
            }
        } else {
            self.selected_items.clear();
            self.selected_items.insert(id);
        }

        self.selection_anchor = Some(id);
    }

    pub fn reorder_item(&mut self, from: Uuid, to: Uuid) {
        if from == to {
            return;
        }

        let items = &mut self.workspace.active_session.items;

        let Some(from_index) = items.iter().position(|item| item.id == from) else {
            return;
        };

        let Some(to_index) = items.iter().position(|item| item.id == to) else {
            return;
        };

        let item = items.remove(from_index);
        items.insert(to_index, item);

        self.persist();
    }

    pub fn persist(&self) {
        if let Err(err) = save_workspace(&self.workspace) {
            eprintln!("Failed to save workspace: {err}");
        }
    }

    pub fn open_item(&self, id: Uuid, cx: &mut Context<Self>) {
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
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            }
        }
    }

    pub fn delete_selected(&mut self) {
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

        let label = item.display_label();

        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(label)
                .placeholder("Enter label")
        });

        self.rename_subscription = Some(cx.subscribe_in(
            &input,
            window,
            move |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let value = input.read(cx).value().to_string();

                    this.rename_label(id, value);
                    this.rename_input = None;
                    this.rename_subscription = None;

                    this.grid_focus.focus(window, cx);
                    cx.notify();
                }
            },
        ));

        self.editing_item = Some(id);
        self.rename_input = Some(input.clone());

        input.update(cx, |state, cx| {
            state.focus(window, cx);
        });

        cx.notify();
    }

    pub fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing_item = None;
        self.rename_input = None;
        self.rename_subscription = None;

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
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgba(0x17171780))
            .child(drag_bar(self.is_pinned_top, cx))
            .child(
                div().flex_1().min_h_0().w_full().overflow_hidden().child(
                    match self.current_page {
                        Page::Home => home_page(
                            &self.workspace,
                            &self.selected_items,
                            &self.grid_focus,
                            self.editing_item,
                            self.rename_input.as_ref(),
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
                    },
                ),
            )
            .into_any_element()
    }
}
