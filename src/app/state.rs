use gpui::{App, WindowHandle};

use crate::{
    easter_eggs::christmas::ChristmasState,
    models::{context_menu::ContextMenuState, settings::Settings, workspace::Workspace},
    state::{
        drag::DragState, editor::EditorState, search::SearchState, selection::SelectionState,
        settings::SettingsState, toast::ToastState, updates::UpdatesState,
    },
    views::quick_look::QuickLook,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
    About,
    Diagnostics,
}

pub struct PeeHole {
    pub christmas: ChristmasState,

    pub current_page: Page,

    pub settings: SettingsState,
    pub selection: SelectionState,
    pub drag: DragState,
    pub editor: EditorState,
    pub search: SearchState,
    pub updates: UpdatesState,

    pub workspace: Workspace,

    pub context_menu: Option<ContextMenuState>,
    pub quick_look_opening: bool,
    pub quick_look: Option<WindowHandle<QuickLook>>,
    pub toasts: ToastState,
    pub native_event_task: Option<gpui::Task<()>>,
}

impl PeeHole {
    pub fn new(cx: &App, settings: Settings, workspace: Workspace) -> Self {
        tracing::debug!(
            item_count = workspace.active_session.items.len(),
            "Initializing application state"
        );

        Self {
            christmas: ChristmasState::default(),
            settings: SettingsState::new(settings),
            selection: SelectionState::new(cx),
            editor: EditorState::default(),
            search: SearchState::default(),
            updates: UpdatesState::default(),
            drag: DragState::default(),

            workspace,

            current_page: Page::Home,
            toasts: ToastState::default(),

            native_event_task: None,
            context_menu: None,
            quick_look: None,
            quick_look_opening: false,
        }
    }
}
