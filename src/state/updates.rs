use crate::updater::state::UpdateState;

#[derive(Default)]
pub struct UpdatesState {
    pub status: UpdateState,
    pub task: Option<gpui::Task<()>>,
}
