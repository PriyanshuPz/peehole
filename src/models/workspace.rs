use serde::{Deserialize, Serialize};

use super::session::Session;

#[derive(Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub active_session: Session,
    pub archived_sessions: Vec<Session>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            active_session: Session::new("Untitled".into()),
            archived_sessions: Vec::new(),
        }
    }
}
