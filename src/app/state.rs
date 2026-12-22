use gpui::{App, Window, WindowHandle};

use crate::{
    models::{context_menu::ContextMenuState, workspace::Workspace},
    state::{
        drag::DragState, editor::EditorState, search::SearchState, selection::SelectionState,
        settings::SettingsState, updates::UpdatesState,
    },
    storage::load_workspace,
    views::quick_look::QuickLook,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
    About,
}

pub struct PeeHole {
    pub current_page: Page,

    pub settings: SettingsState,
    pub selection: SelectionState,
    pub drag: DragState,
    pub editor: EditorState,
    pub search: SearchState,
    pub updates: UpdatesState,

    pub workspace: Workspace,

    pub context_menu: Option<ContextMenuState>,

    pub quick_look: Option<WindowHandle<QuickLook>>,

    pub native_event_task: Option<gpui::Task<()>>,
}

impl PeeHole {
    pub fn new(window: &Window, cx: &App) -> Self {
        let workspace = load_workspace().expect("Failed to load Peehole workspace");

        Self {
            settings: SettingsState::new(window),
            selection: SelectionState::new(cx),
            editor: EditorState::default(),
            search: SearchState::default(),
            updates: UpdatesState::default(),
            drag: DragState::default(),
            workspace: workspace,
            current_page: Page::Home,

            native_event_task: None,
            context_menu: None,
            quick_look: None,
        }
    }
}
