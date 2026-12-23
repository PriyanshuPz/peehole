use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::io::Write;
use std::{fs, path::PathBuf};

use crate::models::settings::Settings;
use uuid::Uuid;

use directories::ProjectDirs;

use crate::models::workspace::Workspace;

use crate::error::{AppError, AppResult};

fn workspace_path() -> AppResult<PathBuf> {
    let dirs =
        ProjectDirs::from("in", "P8labs", "Peehole").ok_or(AppError::DirectoryUnavailable)?;

    Ok(dirs.data_local_dir().join("workspace.json"))
}

pub fn load_workspace() -> AppResult<Workspace> {
    let path = workspace_path()?;

    let data = match fs::read(&path) {
        Ok(data) => data,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            tracing::info!("No existing workspace found");

            return Ok(Workspace::default());
        }

        Err(error) => return Err(error.into()),
    };

    let workspace: Workspace = serde_json::from_slice(&data)?;

    tracing::info!(
        items = workspace.active_session.items.len(),
        "Workspace loaded"
    );

    Ok(workspace)
}

pub fn save_workspace(workspace: &Workspace) -> AppResult<()> {
    let path = workspace_path()?;

    let directory = path.parent().ok_or(AppError::DirectoryUnavailable)?;

    fs::create_dir_all(directory)?;

    let data = serde_json::to_vec_pretty(workspace)?;

    let temporary = directory.join(format!("workspace-{}.tmp", uuid::Uuid::new_v4()));

    let result = (|| -> AppResult<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;

        file.write_all(&data)?;
        file.sync_all()?;

        drop(file);

        fs::rename(&temporary, &path)?;

        Ok(())
    })();

    if result.is_err() {
        if let Err(error) = fs::remove_file(&temporary) {
            if error.kind() != ErrorKind::NotFound {
                tracing::warn!(
                    kind = ?error.kind(),
                    "Failed to clean up temporary workspace file"
                );
            }
        }
    }

    result?;

    tracing::debug!(
        items = workspace.active_session.items.len(),
        "Workspace saved"
    );

    Ok(())
}

fn settings_path() -> AppResult<PathBuf> {
    let dirs =
        ProjectDirs::from("in", "P8labs", "Peehole").ok_or(AppError::DirectoryUnavailable)?;

    Ok(dirs.config_dir().join("settings.json"))
}

pub fn load_settings() -> AppResult<Settings> {
    let path = settings_path()?;

    let content = match fs::read(&path) {
        Ok(content) => content,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            tracing::info!("No existing settings found, using defaults");

            return Ok(Settings::default());
        }

        Err(error) => return Err(error.into()),
    };

    let settings: Settings = serde_json::from_slice(&content)?;

    tracing::info!("Settings loaded");

    Ok(settings)
}

pub fn save_settings(settings: &Settings) -> AppResult<()> {
    let path = settings_path()?;

    let directory = path.parent().ok_or(AppError::DirectoryUnavailable)?;

    fs::create_dir_all(directory)?;

    let content = serde_json::to_vec_pretty(settings)?;

    let temporary = directory.join(format!("settings-{}.tmp", Uuid::new_v4()));

    let result = (|| -> AppResult<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;

        file.write_all(&content)?;
        file.sync_all()?;

        drop(file);

        fs::rename(&temporary, &path)?;

        Ok(())
    })();

    if result.is_err() {
        if let Err(error) = fs::remove_file(&temporary) {
            if error.kind() != ErrorKind::NotFound {
                tracing::warn!(
                    kind = ?error.kind(),
                    os_code = ?error.raw_os_error(),
                    "Failed to clean up temporary settings file"
                );
            }
        }
    }

    result?;

    tracing::debug!("Settings saved");

    Ok(())
}
