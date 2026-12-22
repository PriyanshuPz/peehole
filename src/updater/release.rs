use semver::Version;
use serde::Deserialize;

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
    pub checksums: Option<ReleaseAsset>,
    pub signature: Option<ReleaseAsset>,
}

impl GitHubRelease {
    pub fn version(&self) -> Result<Version, semver::Error> {
        Version::parse(self.tag_name.strip_prefix('v').unwrap_or(&self.tag_name))
    }

    pub fn into_update(self) -> Option<AvailableUpdate> {
        let version = self.version().ok()?;

        let installer_name = format!("PeeHole-v{version}-windows-x64-setup.exe");

        let installer = self
            .assets
            .iter()
            .find(|asset| asset.name.eq_ignore_ascii_case(&installer_name))?
            .clone();

        let checksums = self
            .assets
            .iter()
            .find(|asset| asset.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
            .cloned();

        let signature = self
            .assets
            .iter()
            .find(|asset| asset.name.eq_ignore_ascii_case("SHA256SUMS.sig"))
            .cloned();
        Some(AvailableUpdate {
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
