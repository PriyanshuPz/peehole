use gpui::{Pixels, Point};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuTarget {
    File(Uuid),
    Text(Uuid),
    Selection,
    Workspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuAction {
    Open,
    OpenLocation,
    CopyPath,
    CopyText,
    Rename,
    EditText,
    Remove,
    Paste,
    SelectAll,
}

#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub target: ContextMenuTarget,
    pub position: Point<Pixels>,
}
