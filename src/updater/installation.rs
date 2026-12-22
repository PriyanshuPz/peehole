use std::{
    env,
    fs,
    path::PathBuf,
};

use winreg::{
    RegKey,
    enums::HKEY_CURRENT_USER,
};

const INSTALL_REGISTRY_KEY: &str =
    r"Software\P8labs\PeeHole";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallationType {
    Installed {
        directory: PathBuf,
    },
    Portable,
}

pub fn detect_installation() -> InstallationType {
    let Ok(current_exe) = env::current_exe() else {
        return InstallationType::Portable;
    };

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let Ok(key) = hkcu.open_subkey(INSTALL_REGISTRY_KEY) else {
        return InstallationType::Portable;
    };

    let Ok(install_path) = key.get_value::<String, _>("InstallPath") else {
        return InstallationType::Portable;
    };

    let directory = PathBuf::from(install_path);
    let installed_exe = directory.join("PeeHole.exe");

    let Ok(current_exe) = fs::canonicalize(current_exe) else {
        return InstallationType::Portable;
    };

    let Ok(installed_exe) = fs::canonicalize(installed_exe) else {
        return InstallationType::Portable;
    };

    if current_exe
        .to_string_lossy()
        .eq_ignore_ascii_case(&installed_exe.to_string_lossy())
    {
        InstallationType::Installed { directory }
    } else {
        InstallationType::Portable
    }
}