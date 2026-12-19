use gpui::{App, Entity, Subscription, Task, Window};
use gpui_component::input::{InputState, TextareaState};
use uuid::Uuid;

use crate::{
    models::{
        context_menu::ContextMenuState, drag::PendingDrag, search::SearchState,
        workspace::Workspace,
    },
    platform::drag_n_drop::DropRegistration,
    state::{selection::SelectionState, settings::SettingsState},
    storage::load_workspace,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
}

pub struct PeeHole {
    pub current_page: Page,

    pub settings: SettingsState,

    pub selection: SelectionState,

    pub workspace: Workspace,

    pub editing_item: Option<Uuid>,
    pub renaming_item: Option<Uuid>,
    pub rename_input: Option<Entity<InputState>>,
    pub rename_subscription: Option<Subscription>,
    pub rename_error: Option<String>,
    pub editing_text_item: Option<Uuid>,
    pub text_edit_input: Option<Entity<TextareaState>>,

    pub(crate) drop_registration: Option<DropRegistration>,
    pub(crate) drop_task: Option<Task<()>>,
    pub pending_drag: Option<PendingDrag>,

    pub context_menu: Option<ContextMenuState>,

    pub search: SearchState,
    pub search_input: Option<Entity<InputState>>,
    pub search_subscription: Option<Subscription>,
}

impl PeeHole {
    pub fn new(window: &Window, cx: &App) -> Self {
        let workspace = load_workspace().expect("Failed to load Peehole workspace");

        Self {
            settings: SettingsState::new(window),
            selection: SelectionState::new(cx),
            workspace: workspace,
            current_page: Page::Home,
            editing_item: None,
            rename_input: None,
            rename_subscription: None,
            drop_registration: None,
            drop_task: None,
            pending_drag: None,
            renaming_item: None,
            editing_text_item: None,
            rename_error: None,
            context_menu: None,
            text_edit_input: None,
            search: SearchState::default(),
            search_input: None,
            search_subscription: None,
        }
    }
}
