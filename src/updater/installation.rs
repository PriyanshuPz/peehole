use std::{
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use winreg::{RegKey, enums::HKEY_CURRENT_USER};

use crate::error::{AppError, AppResult};

const INSTALL_REGISTRY_KEY: &str = r"Software\P8labs\PeeHole";
const INSTALL_PATH_VALUE: &str = "InstallPath";
const EXECUTABLE_NAME: &str = "PeeHole.exe";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallationType {
    Installed { directory: PathBuf },
    Portable,
}

fn registered_installation() -> AppResult<Option<PathBuf>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let key = match hkcu.open_subkey(INSTALL_REGISTRY_KEY) {
        Ok(key) => key,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            tracing::debug!("Installation registry key not found");

            return Ok(None);
        }

        Err(error) => return Err(error.into()),
    };

    let install_path: String = key.get_value(INSTALL_PATH_VALUE)?;

    let directory = PathBuf::from(install_path);

    validate_installation_path(&directory)?;

    Ok(Some(directory))
}

fn validate_installation_path(path: &Path) -> AppResult<()> {
    if path.as_os_str().is_empty() || !path.is_absolute() {
        return Err(AppError::InvalidInstallationPath);
    }

    Ok(())
}

fn resolve_installation(current_exe: &Path, directory: &Path) -> AppResult<InstallationType> {
    validate_installation_path(directory)?;

    let current_exe = fs::canonicalize(current_exe)?;

    let installed_exe = directory.join(EXECUTABLE_NAME);

    let installed_exe = match fs::canonicalize(&installed_exe) {
        Ok(path) => path,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            tracing::warn!("Registered installation executable no longer exists");

            return Ok(InstallationType::Portable);
        }

        Err(error) => return Err(error.into()),
    };

    if current_exe
        .to_string_lossy()
        .eq_ignore_ascii_case(&installed_exe.to_string_lossy())
    {
        let directory = fs::canonicalize(directory)?;

        tracing::debug!("Registered application installation detected");

        Ok(InstallationType::Installed { directory })
    } else {
        tracing::debug!("Running executable differs from registered installation");

        Ok(InstallationType::Portable)
    }
}

pub fn detect_installation() -> AppResult<InstallationType> {
    tracing::debug!("Detecting application installation type");

    let Some(directory) = registered_installation()? else {
        tracing::debug!("Portable application installation detected");

        return Ok(InstallationType::Portable);
    };

    let current_exe = env::current_exe()?;

    resolve_installation(&current_exe, &directory)
}
