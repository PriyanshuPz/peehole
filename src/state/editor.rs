use gpui::{Entity, Subscription};
use gpui_component::input::{InputState, TextareaState};
use uuid::Uuid;

pub struct RenameState {
    pub id: Uuid,
    pub input: Entity<InputState>,
    pub error: Option<String>,

    // Keeps the input event subscription alive.
    _subscription: Subscription,
}

pub struct TextEditState {
    pub id: Uuid,
    pub input: Entity<TextareaState>,
}

#[derive(Default)]
pub enum EditorState {
    #[default]
    Idle,

    Rename(RenameState),

    Text(TextEditState),
}

impl EditorState {
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::Idle)
    }

    pub fn is_renaming(&self) -> bool {
        matches!(self, Self::Rename(_))
    }

    pub fn is_editing_text(&self) -> bool {
        matches!(self, Self::Text(_))
    }

    pub fn item_id(&self) -> Option<Uuid> {
        match self {
            Self::Idle => None,
            Self::Rename(state) => Some(state.id),
            Self::Text(state) => Some(state.id),
        }
    }

    pub fn is_editing(&self, id: Uuid) -> bool {
        self.item_id() == Some(id)
    }

    pub fn rename(&self) -> Option<&RenameState> {
        match self {
            Self::Rename(state) => Some(state),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&TextEditState> {
        match self {
            Self::Text(state) => Some(state),
            _ => None,
        }
    }

    pub fn start_rename(
        &mut self,
        id: Uuid,
        input: Entity<InputState>,
        subscription: Subscription,
    ) {
        *self = Self::Rename(RenameState {
            id,
            input,
            error: None,
            _subscription: subscription,
        });
    }

    pub fn rename_input_for(&self, id: Uuid) -> Option<&Entity<InputState>> {
        self.rename()
            .filter(|state| state.id == id)
            .map(|state| &state.input)
    }

    pub fn start_text(&mut self, id: Uuid, input: Entity<TextareaState>) {
        *self = Self::Text(TextEditState { id, input });
    }

    pub fn set_rename_error(&mut self, error: String) {
        if let Self::Rename(state) = self {
            state.error = Some(error);
        }
    }

    pub fn clear(&mut self) {
        *self = Self::Idle;
    }
}
