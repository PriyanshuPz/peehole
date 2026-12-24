use std::{
    ffi::OsString,
    fs::{self, File},
    io::Read,
    path::Path,
    process::Command,
};

use semver::Version;

use crate::{
    error::{AppError, AppResult},
    version::APP_VERSION,
};

use super::{
    authenticity::verify_installer,
    installation::{InstallationType, detect_installation},
    release::AvailableUpdate,
};

const MANIFEST_FILENAME: &str = "SHA256SUMS.txt";
const SIGNATURE_FILENAME: &str = "SHA256SUMS.sig";
const INSTALLATION_LOG_FILENAME: &str = "installation.log";

const MAX_MANIFEST_SIZE: u64 = 64 * 1024;
const MAX_INSTALLER_SIZE: u64 = 512 * 1024 * 1024;
const SIGNATURE_SIZE: u64 = 64;

fn validate_version(current: &Version, target: &Version) -> AppResult<()> {
    if target.cmp_precedence(current).is_le() {
        return Err(AppError::InvalidUpdateVersion);
    }

    Ok(())
}

fn validate_installer_filename(path: &Path, version: &Version) -> AppResult<()> {
    let expected = format!("PeeHole-v{version}-windows-x64-setup.exe");

    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(AppError::InvalidInstallerFilename)?;

    if filename != expected {
        return Err(AppError::InvalidInstallerFilename);
    }

    Ok(())
}

fn validate_installer_size(path: &Path, expected: u64) -> AppResult<()> {
    let metadata = fs::metadata(path).map_err(AppError::CachedUpdateRead)?;

    if !metadata.is_file() || metadata.len() == 0 {
        return Err(AppError::InvalidReleaseAssetSize);
    }

    let actual = metadata.len();

    if actual > MAX_INSTALLER_SIZE {
        return Err(AppError::DownloadSizeLimit);
    }

    if actual > expected {
        return Err(AppError::DownloadSizeExceeded {
            expected,
            received: actual,
        });
    }

    if actual < expected {
        return Err(AppError::IncompleteDownload {
            expected,
            received: actual,
        });
    }

    Ok(())
}

fn read_cached_asset(path: &Path, maximum: u64) -> AppResult<Vec<u8>> {
    let file = File::open(path).map_err(AppError::CachedUpdateRead)?;

    let mut bytes = Vec::new();

    file.take(maximum + 1)
        .read_to_end(&mut bytes)
        .map_err(AppError::CachedUpdateRead)?;

    if bytes.is_empty() {
        return Err(AppError::InvalidReleaseAssetSize);
    }

    if bytes.len() as u64 > maximum {
        return Err(AppError::DownloadSizeLimit);
    }

    Ok(bytes)
}

fn ensure_installed() -> AppResult<()> {
    match detect_installation()? {
        InstallationType::Installed { .. } => Ok(()),

        InstallationType::Portable => Err(AppError::PortableInstallation),
    }
}

fn installer_command(installer: &Path, directory: &Path) -> Command {
    let log_path = directory.join(INSTALLATION_LOG_FILENAME);

    let mut log_argument = OsString::from("/LOG=");

    log_argument.push(log_path.as_os_str());

    let mut command = Command::new(installer);

    command
        .arg("/VERYSILENT")
        .arg("/SUPPRESSMSGBOXES")
        .arg("/NORESTART")
        .arg("/CLOSEAPPLICATIONS")
        .arg("/UPDATE=1")
        .arg(log_argument)
        .current_dir(directory);

    command
}

pub fn launch_installer(update: &AvailableUpdate, installer_path: &Path) -> AppResult<()> {
    tracing::info!(
        target_version = %update.version,
        "Preparing verified update installation"
    );

    ensure_installed()?;

    let current = Version::parse(APP_VERSION).map_err(AppError::InvalidAppVersion)?;

    validate_version(&current, &update.version)?;

    validate_installer_filename(installer_path, &update.version)?;

    // Use an absolute, resolved executable path.
    let installer_path = fs::canonicalize(installer_path).map_err(AppError::CachedUpdateRead)?;

    validate_installer_filename(&installer_path, &update.version)?;

    let directory = installer_path
        .parent()
        .ok_or(AppError::InvalidInstallerDirectory)?;

    validate_installer_size(&installer_path, update.installer.size)?;

    let manifest = read_cached_asset(&directory.join(MANIFEST_FILENAME), MAX_MANIFEST_SIZE)?;

    let signature = read_cached_asset(&directory.join(SIGNATURE_FILENAME), SIGNATURE_SIZE)?;

    if signature.len() != SIGNATURE_SIZE as usize {
        return Err(AppError::InvalidReleaseSignatureSize);
    }

    tracing::debug!(
        current_version = %current,
        target_version = %update.version,
        "Revalidating cached installer before execution"
    );

    // Never execute an installer without authenticating
    // its signed manifest and verifying its checksum.
    verify_installer(&installer_path, &manifest, &signature).map_err(|error| match error {
        AppError::Io(source) => AppError::CachedUpdateRead(source),

        error => error,
    })?;

    let child = installer_command(&installer_path, directory)
        .spawn()
        .map_err(AppError::InstallerLaunch)?;

    tracing::info!(
        target_version = %update.version,
        installer_pid = child.id(),
        "Verified update installer launched"
    );

    Ok(())
}
