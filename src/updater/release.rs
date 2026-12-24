use semver::Version;
use serde::Deserialize;

use crate::error::{AppError, AppResult};

const CHECKSUM_ASSET_NAME: &str = "SHA256SUMS.txt";
const SIGNATURE_ASSET_NAME: &str = "SHA256SUMS.sig";

const ED25519_SIGNATURE_SIZE: u64 = 64;

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub html_url: String,
    pub draft: bool,
    pub prerelease: bool,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    pub digest: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AvailableUpdate {
    pub version: Version,
    pub name: String,
    pub notes: String,
    pub release_url: String,

    pub installer: ReleaseAsset,
    pub checksums: ReleaseAsset,
    pub signature: ReleaseAsset,
}

impl GitHubRelease {
    pub fn version(&self) -> AppResult<Version> {
        Version::parse(self.tag_name.strip_prefix('v').unwrap_or(&self.tag_name))
            .map_err(AppError::InvalidReleaseVersion)
    }

    fn find_asset(&self, name: &str) -> AppResult<Option<&ReleaseAsset>> {
        let mut matches = self
            .assets
            .iter()
            .filter(|asset| asset.name.eq_ignore_ascii_case(name));

        let asset = matches.next();

        if matches.next().is_some() {
            return Err(AppError::DuplicateReleaseAsset);
        }

        Ok(asset)
    }

    pub fn into_update(self) -> AppResult<AvailableUpdate> {
        let version = self.version()?;

        let installer_name = format!("PeeHole-v{version}-windows-x64-setup.exe");

        let installer = self
            .find_asset(&installer_name)?
            .ok_or(AppError::MissingReleaseInstaller)?
            .clone();

        let checksums = self
            .find_asset(CHECKSUM_ASSET_NAME)?
            .ok_or(AppError::MissingReleaseChecksums)?
            .clone();

        let signature = self
            .find_asset(SIGNATURE_ASSET_NAME)?
            .ok_or(AppError::MissingReleaseSignature)?
            .clone();

        if installer.size == 0 || checksums.size == 0 {
            return Err(AppError::InvalidReleaseAssetSize);
        }

        if signature.size != ED25519_SIGNATURE_SIZE {
            return Err(AppError::InvalidReleaseSignatureSize);
        }

        tracing::trace!(
            version = %version,
            installer_size = installer.size,
            checksum_size = checksums.size,
            signature_size = signature.size,
            "Release asset metadata validated"
        );

        Ok(AvailableUpdate {
            name: self.name.unwrap_or_else(|| format!("PeeHole v{version}")),

            version,
            notes: self.body.unwrap_or_default(),
            release_url: self.html_url,

            installer,
            checksums,
            signature,
        })
    }
}
