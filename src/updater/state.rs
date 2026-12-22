use std::path::PathBuf;

use super::release::AvailableUpdate;

#[derive(Debug, Clone, Default)]
pub enum UpdateState {
    #[default]
    Idle,

    Checking,

    UpToDate,

    Available(AvailableUpdate),

    Downloading {
        update: AvailableUpdate,
        downloaded: u64,
        total: u64,
    },

    Verifying {
        update: AvailableUpdate,
    },

    ReadyToInstall {
        update: AvailableUpdate,
        installer_path: PathBuf,
    },

    Installing,

    Failed(String),
}

impl UpdateState {
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Downloading { .. } | Self::Verifying { .. } | Self::Installing
        )
    }

    pub fn available(&self) -> Option<&AvailableUpdate> {
        match self {
            Self::Available(update)
            | Self::Downloading { update, .. }
            | Self::Verifying { update }
            | Self::ReadyToInstall { update, .. } => Some(update),

            _ => None,
        }
    }

    pub fn progress(&self) -> Option<f32> {
        match self {
            Self::Downloading {
                downloaded, total, ..
            } if *total > 0 => Some((*downloaded as f64 / *total as f64).clamp(0.0, 1.0) as f32),

            Self::Verifying { .. } | Self::ReadyToInstall { .. } => Some(1.0),

            _ => None,
        }
    }
}
