use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use directories::ProjectDirs;
use uuid::Uuid;

use crate::updater::{authenticity::verify_manifest, release::ReleaseAsset};

use super::{
    release::AvailableUpdate,
    verification::{find_checksum, verify_file},
};

const MAX_INSTALLER_SIZE: u64 = 512 * 1024 * 1024;
const MAX_MANIFEST_SIZE: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub enum DownloadEvent {
    Progress { downloaded: u64, total: u64 },
    Verifying,
}

#[derive(Debug)]
pub enum DownloadError {
    Cancelled,
    Failed(String),
}

impl From<String> for DownloadError {
    fn from(error: String) -> Self {
        Self::Failed(error)
    }
}

impl From<std::io::Error> for DownloadError {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

fn update_directory() -> Result<PathBuf, DownloadError> {
    let dirs = ProjectDirs::from("in", "P8labs", "Peehole")
        .ok_or_else(|| DownloadError::Failed("Application cache directory unavailable".into()))?;

    let directory = dirs.cache_dir().join("updates");

    fs::create_dir_all(&directory)?;

    Ok(directory)
}

fn create_agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(600)))
        .https_only(true)
        .build();

    config.into()
}

fn validate_url(url: &str) -> Result<(), DownloadError> {
    const ALLOWED_PREFIXES: &[&str] = &[
        "https://github.com/priyanshupz/peehole/releases/download/",
        "https://github.com/p8labs/peehole/releases/download/",
    ];

    let normalized = url.to_ascii_lowercase();

    if !ALLOWED_PREFIXES
        .iter()
        .any(|prefix| normalized.starts_with(prefix))
    {
        return Err(DownloadError::Failed(format!(
            "Unexpected release download URL: {url}"
        )));
    }

    Ok(())
}

fn check_cancelled(cancelled: &AtomicBool) -> Result<(), DownloadError> {
    if cancelled.load(Ordering::Relaxed) {
        return Err(DownloadError::Cancelled);
    }

    Ok(())
}

fn download_signed_manifest(
    agent: &ureq::Agent,
    update: &AvailableUpdate,
) -> Result<(Vec<u8>, Vec<u8>), DownloadError> {
    const SIGNATURE_SIZE: u64 = 64;

    let manifest_asset = update
        .checksums
        .as_ref()
        .ok_or_else(|| DownloadError::Failed("Release checksum manifest is missing".into()))?;

    let signature_asset = update
        .signature
        .as_ref()
        .ok_or_else(|| DownloadError::Failed("This release is not signed".into()))?;

    if manifest_asset.name != "SHA256SUMS.txt" {
        return Err(DownloadError::Failed(
            "Unexpected checksum manifest filename".into(),
        ));
    }

    if signature_asset.name != "SHA256SUMS.sig" {
        return Err(DownloadError::Failed(
            "Unexpected signature filename".into(),
        ));
    }

    if signature_asset.size != SIGNATURE_SIZE {
        return Err(DownloadError::Failed(
            "Invalid Ed25519 signature size".into(),
        ));
    }

    let manifest = download_small_asset(agent, manifest_asset, MAX_MANIFEST_SIZE)?;

    let signature = download_small_asset(agent, signature_asset, SIGNATURE_SIZE)?;

    if signature.len() != SIGNATURE_SIZE as usize {
        return Err(DownloadError::Failed(
            "Invalid downloaded signature size".into(),
        ));
    }

    verify_manifest(&manifest, &signature)?;

    Ok((manifest, signature))
}

fn download_small_asset(
    agent: &ureq::Agent,
    asset: &ReleaseAsset,
    max_size: u64,
) -> Result<Vec<u8>, DownloadError> {
    validate_url(&asset.browser_download_url)?;

    if asset.size == 0 || asset.size > max_size {
        return Err(DownloadError::Failed(
            "Invalid verification asset size".into(),
        ));
    }

    let mut response = agent
        .get(&asset.browser_download_url)
        .header("User-Agent", "PeeHole-Updater")
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|error| error.to_string())?;

    let mut bytes = Vec::new();

    response
        .body_mut()
        .as_reader()
        .take(max_size + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 != asset.size {
        return Err(DownloadError::Failed(
            "Incomplete verification asset".into(),
        ));
    }

    Ok(bytes)
}

pub fn download_installer(
    update: &AvailableUpdate,
    cancelled: &AtomicBool,
    mut on_event: impl FnMut(DownloadEvent),
) -> Result<PathBuf, DownloadError> {
    check_cancelled(cancelled)?;

    let filename = format!("PeeHole-v{}-windows-x64-setup.exe", update.version);

    let asset = &update.installer;

    if asset.name != filename {
        return Err(DownloadError::Failed(
            "Unexpected installer filename".into(),
        ));
    }

    validate_url(&asset.browser_download_url)?;

    let total = asset.size;

    if total == 0 || total > MAX_INSTALLER_SIZE {
        return Err(DownloadError::Failed("Invalid installer size".into()));
    }

    let agent = create_agent();

    // Download and authenticate the signed checksum manifest.
    let (manifest, signature) = download_signed_manifest(&agent, update)?;

    check_cancelled(cancelled)?;

    let manifest_text =
        std::str::from_utf8(&manifest).map_err(|_| "Invalid checksum manifest".to_string())?;

    let checksum = find_checksum(manifest_text, &filename)?;

    // Create an isolated directory for this download.
    let directory = update_directory()?.join(Uuid::new_v4().to_string());

    fs::create_dir(&directory)?;

    let destination = directory.join(&filename);
    let temporary = directory.join(format!("{filename}.part"));

    let manifest_path = directory.join("SHA256SUMS.txt");
    let signature_path = directory.join("SHA256SUMS.sig");

    let result = (|| -> Result<PathBuf, DownloadError> {
        check_cancelled(cancelled)?;

        let mut response = agent
            .get(&asset.browser_download_url)
            .header("User-Agent", "PeeHole-Updater")
            .header("Accept-Encoding", "identity")
            .call()
            .map_err(|error| error.to_string())?;

        let mut reader = response.body_mut().as_reader();

        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;

        let mut buffer = [0u8; 64 * 1024];
        let mut downloaded = 0u64;

        on_event(DownloadEvent::Progress { downloaded, total });

        loop {
            check_cancelled(cancelled)?;

            let count = reader.read(&mut buffer)?;

            if count == 0 {
                break;
            }

            downloaded += count as u64;

            if downloaded > total {
                return Err(DownloadError::Failed(
                    "Download exceeds expected file size".into(),
                ));
            }

            file.write_all(&buffer[..count])?;

            on_event(DownloadEvent::Progress { downloaded, total });
        }

        if downloaded != total {
            return Err(DownloadError::Failed(format!(
                "Incomplete download: expected {total}, received {downloaded}"
            )));
        }

        file.sync_all()?;
        drop(file);

        check_cancelled(cancelled)?;

        // Verify the downloaded installer.
        on_event(DownloadEvent::Verifying);

        verify_file(&temporary, &checksum)?;

        check_cancelled(cancelled)?;

        // Preserve the original signed manifest bytes.
        // Required for authentication before installation.
        fs::write(&manifest_path, &manifest)?;
        fs::write(&signature_path, &signature)?;

        check_cancelled(cancelled)?;

        // Only expose the executable after verification succeeds.
        fs::rename(&temporary, &destination)?;

        check_cancelled(cancelled)?;

        Ok(destination)
    })();

    // Remove incomplete or invalid downloads.
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
    }

    result
}
