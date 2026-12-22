use std::path::PathBuf;

use super::{crashes_directory, logs_directory};

#[derive(Debug, Clone)]
pub struct DiagnosticInfo {
    pub version: &'static str,
    pub architecture: &'static str,
    pub platform: &'static str,
    pub build_type: &'static str,
    pub _logs_path: Option<PathBuf>,
    pub _crashes_path: Option<PathBuf>,
}

impl DiagnosticInfo {
    pub fn collect() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            architecture: std::env::consts::ARCH,
            platform: std::env::consts::OS,

            build_type: if cfg!(debug_assertions) {
                "Debug"
            } else {
                "Release"
            },

            _logs_path: logs_directory().ok(),
            _crashes_path: crashes_directory().ok(),
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "PeeHole {}\n\
             Platform: {}\n\
             Architecture: {}\n\
             Build: {}",
            self.version, self.platform, self.architecture, self.build_type,
        )
    }
}
