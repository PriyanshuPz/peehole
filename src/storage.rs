use std::{fs, io, path::PathBuf};

use directories::ProjectDirs;

use crate::models::workspace::Workspace;

fn workspace_path() -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("in", "P8labs", "Peehole")
        .ok_or_else(|| io::Error::other("Application directory unavailable"))?;

    let dir = dirs.data_local_dir();

    fs::create_dir_all(dir)?;

    Ok(dir.join("workspace.json"))
}

pub fn load_workspace() -> io::Result<Workspace> {
    let path = workspace_path()?;

    match fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data).map_err(io::Error::other),

        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Workspace::default()),

        Err(err) => Err(err),
    }
}

pub fn save_workspace(workspace: &Workspace) -> io::Result<()> {
    let path = workspace_path()?;
    let temp = path.with_extension("tmp");

    let data = serde_json::to_vec_pretty(workspace).map_err(io::Error::other)?;

    fs::write(&temp, data)?;
    fs::rename(&temp, &path)?;

    Ok(())
}

use crate::models::settings::Settings;

fn settings_path() -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("in", "P8labs", "Peehole")
        .ok_or_else(|| io::Error::other("Cannot locate config directory"))?;

    Ok(dirs.config_dir().join("settings.json"))
}

pub fn load_settings() -> io::Result<Settings> {
    let path = settings_path()?;

    match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str(&content).map_err(io::Error::other),

        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),

        Err(err) => Err(err),
    }
}

pub fn save_settings(settings: &Settings) -> io::Result<()> {
    let path = settings_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;

    fs::write(path, content)?;

    Ok(())
}
