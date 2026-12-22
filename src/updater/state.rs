use super::release::AvailableUpdate;

#[derive(Debug, Clone, Default)]
pub enum UpdateState {
    #[default]
    Idle,

    Checking,

    UpToDate,

    Available(AvailableUpdate),

    Failed(String),
}

impl UpdateState {
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Checking)
    }

    pub fn available(&self) -> Option<&AvailableUpdate> {
        match self {
            Self::Available(update) => Some(update),
            _ => None,
        }
    }
}
