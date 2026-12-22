use std::{fs, path::Path, process::Command};

use crate::version::APP_VERSION;

use super::{
    authenticity::verify_installer,
    installation::{InstallationType, detect_installation},
    release::AvailableUpdate,
};

pub fn launch_installer(update: &AvailableUpdate, installer_path: &Path) -> Result<(), String> {
    if !matches!(detect_installation(), InstallationType::Installed { .. }) {
        return Err("Automatic installation is unavailable in portable mode.".into());
    }

    let expected_filename = format!("PeeHole-v{}-windows-x64-setup.exe", update.version);

    let filename = installer_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid installer filename")?;

    if filename != expected_filename {
        return Err("Unexpected installer filename".into());
    }

    let current = semver::Version::parse(APP_VERSION).map_err(|error| error.to_string())?;

    if update.version.cmp_precedence(&current).is_le() {
        return Err("Cannot install an older or identical version".into());
    }

    let directory = installer_path
        .parent()
        .ok_or("Invalid installer directory")?;

    let manifest = fs::read(directory.join("SHA256SUMS.txt")).map_err(|error| error.to_string())?;

    let signature =
        fs::read(directory.join("SHA256SUMS.sig")).map_err(|error| error.to_string())?;

    // Verify again immediately before execution.
    verify_installer(installer_path, &manifest, &signature)?;

    let log_path = directory.join("installation.log");

    Command::new(installer_path)
        .arg("/VERYSILENT")
        .arg("/SUPPRESSMSGBOXES")
        .arg("/NORESTART")
        .arg("/CLOSEAPPLICATIONS")
        .arg("/UPDATE=1")
        .arg(format!("/LOG={}", log_path.display()))
        .current_dir(directory)
        .spawn()
        .map_err(|error| format!("Failed to launch installer: {error}"))?;

    Ok(())
}
