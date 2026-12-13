use gpui::{
    AppContext, ClipboardItem, Context, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window, div, rgba,
};
use gpui::{Entity, Subscription};
use gpui_component::input::{InputEvent, InputState};
use std::collections::HashSet;
use std::path::PathBuf;
use uuid::Uuid;

use crate::models::item::{Item, ItemContent};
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
    pub workspace: Workspace,
    pub selected_items: HashSet<Uuid>,
    pub selection_anchor: Option<Uuid>,
    pub editing_item: Option<Uuid>,
    pub grid_focus: FocusHandle,

    pub rename_input: Option<Entity<InputState>>,
    pub rename_subscription: Option<Subscription>,
}

impl PeeHole {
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
                div().flex_1().child(match self.current_page {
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
                    Page::Settings => settings_page(cx).into_any_element(),
                }),
            )
    }
}
