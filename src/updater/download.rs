use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use directories::ProjectDirs;
use uuid::Uuid;

use crate::error::{AppError, AppResult, report_error};

use super::{
    authenticity::verify_manifest,
    release::{AvailableUpdate, ReleaseAsset},
    verification::{find_checksum, verify_file},
};

const MAX_INSTALLER_SIZE: u64 = 512 * 1024 * 1024;
const MAX_MANIFEST_SIZE: u64 = 64 * 1024;

const SIGNATURE_SIZE: u64 = 64;
const DOWNLOAD_BUFFER_SIZE: usize = 64 * 1024;

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

const MANIFEST_FILENAME: &str = "SHA256SUMS.txt";
const SIGNATURE_FILENAME: &str = "SHA256SUMS.sig";

const ALLOWED_PREFIXES: &[&str] = &[
    "https://github.com/priyanshupz/peehole/releases/download/",
    "https://github.com/p8labs/peehole/releases/download/",
];

#[derive(Debug, Clone)]
pub enum DownloadEvent {
    Progress { downloaded: u64, total: u64 },

    Verifying,
}

// ---------------------------------------------------------
// Download directory
// ---------------------------------------------------------

fn update_directory() -> AppResult<PathBuf> {
    let dirs =
        ProjectDirs::from("in", "P8labs", "Peehole").ok_or(AppError::DirectoryUnavailable)?;

    let directory = dirs.cache_dir().join("updates");

    fs::create_dir_all(&directory)?;

    Ok(directory)
}

// ---------------------------------------------------------
// Network
// ---------------------------------------------------------

fn create_agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .https_only(true)
        .build();

    config.into()
}

fn validate_url(url: &str) -> AppResult<()> {
    let normalized = url.to_ascii_lowercase();

    if !ALLOWED_PREFIXES
        .iter()
        .any(|prefix| normalized.starts_with(prefix))
    {
        return Err(AppError::InvalidDownloadUrl);
    }

    Ok(())
}

fn request_asset(
    agent: &ureq::Agent,
    asset: &ReleaseAsset,
) -> AppResult<ureq::http::Response<ureq::Body>> {
    validate_url(&asset.browser_download_url)?;

    tracing::debug!(
        asset = %asset.name,
        expected_bytes = asset.size,
        "Requesting release asset"
    );

    agent
        .get(&asset.browser_download_url)
        .header(
            "User-Agent",
            concat!("PeeHole-Updater/", env!("CARGO_PKG_VERSION")),
        )
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(AppError::DownloadRequest)
}

// ---------------------------------------------------------
// Validation
// ---------------------------------------------------------

fn check_cancelled(cancelled: &AtomicBool) -> AppResult<()> {
    if cancelled.load(Ordering::Relaxed) {
        return Err(AppError::Cancelled);
    }

    Ok(())
}

fn validate_asset_size(size: u64, maximum: u64) -> AppResult<()> {
    if size == 0 {
        return Err(AppError::InvalidReleaseAssetSize);
    }

    if size > maximum {
        return Err(AppError::DownloadSizeLimit);
    }

    Ok(())
}

fn verify_download_size(expected: u64, received: u64) -> AppResult<()> {
    if received > expected {
        return Err(AppError::DownloadSizeExceeded { expected, received });
    }

    if received < expected {
        return Err(AppError::IncompleteDownload { expected, received });
    }

    Ok(())
}

// ---------------------------------------------------------
// Streaming
// ---------------------------------------------------------

fn stream_asset(
    reader: &mut impl Read,
    writer: &mut impl Write,
    total: u64,
    cancelled: &AtomicBool,
    mut on_progress: impl FnMut(u64),
) -> AppResult<()> {
    let mut buffer = [0u8; DOWNLOAD_BUFFER_SIZE];
    let mut downloaded = 0u64;

    check_cancelled(cancelled)?;

    on_progress(downloaded);

    loop {
        check_cancelled(cancelled)?;

        let count = match reader.read(&mut buffer) {
            Ok(count) => count,

            Err(error) if error.kind() == ErrorKind::Interrupted => {
                continue;
            }

            Err(error) => {
                check_cancelled(cancelled)?;

                return Err(error.into());
            }
        };

        check_cancelled(cancelled)?;

        if count == 0 {
            break;
        }

        let received = downloaded + count as u64;

        if received > total {
            return Err(AppError::DownloadSizeExceeded {
                expected: total,
                received,
            });
        }

        writer.write_all(&buffer[..count])?;

        downloaded = received;

        on_progress(downloaded);
    }

    verify_download_size(total, downloaded)?;

    check_cancelled(cancelled)?;

    Ok(())
}

// ---------------------------------------------------------
// Verification assets
// ---------------------------------------------------------

fn download_small_asset(
    agent: &ureq::Agent,
    asset: &ReleaseAsset,
    max_size: u64,
    cancelled: &AtomicBool,
) -> AppResult<Vec<u8>> {
    check_cancelled(cancelled)?;

    validate_asset_size(asset.size, max_size)?;

    let mut response = request_asset(agent, asset)?;

    check_cancelled(cancelled)?;

    let mut reader = response.body_mut().as_reader();

    let mut bytes = Vec::with_capacity(asset.size as usize);

    stream_asset(&mut reader, &mut bytes, asset.size, cancelled, |_| {})?;

    tracing::debug!(
        asset = %asset.name,
        downloaded_bytes = bytes.len(),
        "Verification asset downloaded"
    );

    Ok(bytes)
}

fn download_signed_manifest(
    agent: &ureq::Agent,
    update: &AvailableUpdate,
    cancelled: &AtomicBool,
) -> AppResult<(Vec<u8>, Vec<u8>)> {
    check_cancelled(cancelled)?;

    let manifest_asset = &update.checksums;
    let signature_asset = &update.signature;

    if !manifest_asset.name.eq_ignore_ascii_case(MANIFEST_FILENAME) {
        return Err(AppError::InvalidVerificationAssetName);
    }

    if !signature_asset
        .name
        .eq_ignore_ascii_case(SIGNATURE_FILENAME)
    {
        return Err(AppError::InvalidVerificationAssetName);
    }

    validate_asset_size(manifest_asset.size, MAX_MANIFEST_SIZE)?;

    if signature_asset.size != SIGNATURE_SIZE {
        return Err(AppError::InvalidReleaseSignatureSize);
    }

    validate_url(&manifest_asset.browser_download_url)?;
    validate_url(&signature_asset.browser_download_url)?;

    let manifest = download_small_asset(agent, manifest_asset, MAX_MANIFEST_SIZE, cancelled)?;

    let signature = download_small_asset(agent, signature_asset, SIGNATURE_SIZE, cancelled)?;

    check_cancelled(cancelled)?;

    verify_manifest(&manifest, &signature)?;

    tracing::debug!("Signed checksum manifest authenticated");

    Ok((manifest, signature))
}

// ---------------------------------------------------------
// File operations
// ---------------------------------------------------------

fn write_verification_asset(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;

    file.write_all(bytes)?;
    file.sync_all()?;

    Ok(())
}

fn cleanup_download(directory: &Path) {
    match fs::remove_dir_all(directory) {
        Ok(()) => {
            tracing::debug!("Incomplete update download removed");
        }

        Err(error) if error.kind() == ErrorKind::NotFound => {
            // Already removed.
        }

        Err(error) => {
            report_error("updater.download.cleanup", &AppError::from(error));
        }
    }
}

// ---------------------------------------------------------
// Installer download
// ---------------------------------------------------------

pub fn download_installer(
    update: &AvailableUpdate,
    cancelled: &AtomicBool,
    mut on_event: impl FnMut(DownloadEvent),
) -> AppResult<PathBuf> {
    check_cancelled(cancelled)?;

    let filename = format!("PeeHole-v{}-windows-x64-setup.exe", update.version,);

    let asset = &update.installer;

    if asset.name != filename {
        return Err(AppError::InvalidInstallerFilename);
    }

    validate_url(&asset.browser_download_url)?;

    let total = asset.size;

    validate_asset_size(total, MAX_INSTALLER_SIZE)?;

    tracing::info!(
        version = %update.version,
        total_bytes = total,
        "Starting application update download"
    );

    let agent = create_agent();

    // Authenticate the manifest before downloading
    // or trusting the installer.
    let (manifest, signature) = download_signed_manifest(&agent, update, cancelled)?;

    check_cancelled(cancelled)?;

    let manifest_text =
        std::str::from_utf8(&manifest).map_err(AppError::InvalidChecksumManifest)?;

    let checksum = find_checksum(manifest_text, &filename)?;

    // Each download gets an isolated directory.
    let directory = update_directory()?.join(Uuid::new_v4().to_string());

    fs::create_dir(&directory)?;

    let destination = directory.join(&filename);

    let temporary = directory.join(format!("{filename}.part"));

    let manifest_path = directory.join(MANIFEST_FILENAME);

    let signature_path = directory.join(SIGNATURE_FILENAME);

    let result = (|| -> AppResult<PathBuf> {
        check_cancelled(cancelled)?;

        let mut response = request_asset(&agent, asset)?;

        check_cancelled(cancelled)?;

        let mut reader = response.body_mut().as_reader();

        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;

        stream_asset(&mut reader, &mut file, total, cancelled, |downloaded| {
            on_event(DownloadEvent::Progress { downloaded, total });
        })?;

        file.sync_all()?;

        drop(file);

        check_cancelled(cancelled)?;

        tracing::debug!(downloaded_bytes = total, "Installer download completed");

        on_event(DownloadEvent::Verifying);

        verify_file(&temporary, &checksum)?;

        check_cancelled(cancelled)?;

        // Preserve the original signed bytes for
        // authentication immediately before installation.
        write_verification_asset(&manifest_path, &manifest)?;

        write_verification_asset(&signature_path, &signature)?;

        check_cancelled(cancelled)?;

        // Expose the executable only after verification.
        fs::rename(&temporary, &destination)?;

        check_cancelled(cancelled)?;

        Ok(destination)
    })();

    match &result {
        Ok(_) => {
            tracing::info!(
                version = %update.version,
                total_bytes = total,
                "Update downloaded and verified successfully"
            );
        }

        Err(error) => {
            if error.is_cancelled() {
                tracing::debug!(
                    version = %update.version,
                    "Update download cancelled"
                );
            } else {
                tracing::debug!(
                    version = %update.version,
                    code = error.code(),
                    "Update download terminated"
                );
            }

            cleanup_download(&directory);
        }
    }

    result
}
