use std::time::Duration;

use semver::Version;

use crate::{models::settings::UpdateChannel, version::APP_VERSION};

use super::release::{AvailableUpdate, GitHubRelease};

const RELEASES_URL: &str = "https://api.github.com/repos/priyanshupz/peehole/releases?per_page=100";

pub fn check_for_updates(channel: UpdateChannel) -> Result<Option<AvailableUpdate>, String> {
    let current = Version::parse(APP_VERSION).map_err(|err| err.to_string())?;

    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build();

    let agent: ureq::Agent = config.into();

    let releases: Vec<GitHubRelease> = agent
        .get(RELEASES_URL)
        .header("User-Agent", concat!("PeeHole/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| format!("Update check failed: {err}"))?
        .body_mut()
        .read_json()
        .map_err(|err| format!("Invalid release response: {err}"))?;

    Ok(select_update(&current, channel, releases))
}

pub fn select_update(
    current: &Version,
    channel: UpdateChannel,
    releases: Vec<GitHubRelease>,
) -> Option<AvailableUpdate> {
    releases
        .into_iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let version = release.version().ok()?;

            if channel == UpdateChannel::Stable && (release.prerelease || !version.pre.is_empty()) {
                return None;
            }

            if version.cmp_precedence(current).is_le() {
                return None;
            }

            release.into_update()
        })
        .max_by(|a, b| a.version.cmp_precedence(&b.version))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::updater::release::ReleaseAsset;

    fn release(version: &str) -> GitHubRelease {
        let parsed = Version::parse(version).unwrap();

        GitHubRelease {
            tag_name: format!("v{version}"),
            name: Some(format!("PeeHole {version}")),
            body: Some("Release notes".into()),
            html_url: "https://example.com/release".into(),
            draft: false,
            prerelease: !parsed.pre.is_empty(),
            assets: vec![ReleaseAsset {
                name: format!("PeeHole-v{version}-windows-x64-setup.exe"),
                size: 1024,
                browser_download_url: "https://example.com/setup.exe".into(),
                digest: None,
            }],
        }
    }

    fn version(value: &str) -> Version {
        Version::parse(value).unwrap()
    }

    #[test]
    fn detects_newer_release() {
        let update = select_update(
            &version("0.2.1"),
            UpdateChannel::Stable,
            vec![release("0.3.0")],
        );

        assert_eq!(update.unwrap().version, version("0.3.0"));
    }

    #[test]
    fn ignores_current_version() {
        assert!(
            select_update(
                &version("1.0.0"),
                UpdateChannel::Stable,
                vec![release("1.0.0")],
            )
            .is_none()
        );
    }

    #[test]
    fn prevents_downgrades() {
        assert!(
            select_update(
                &version("1.1.0"),
                UpdateChannel::Stable,
                vec![release("1.0.0")],
            )
            .is_none()
        );
    }

    #[test]
    fn stable_ignores_prereleases() {
        assert!(
            select_update(
                &version("1.0.0"),
                UpdateChannel::Stable,
                vec![release("1.1.0-beta.1")],
            )
            .is_none()
        );
    }

    #[test]
    fn preview_accepts_prereleases() {
        let update = select_update(
            &version("1.0.0"),
            UpdateChannel::Preview,
            vec![release("1.1.0-beta.1")],
        );

        assert_eq!(update.unwrap().version, version("1.1.0-beta.1"));
    }

    #[test]
    fn selects_highest_version() {
        let update = select_update(
            &version("1.0.0"),
            UpdateChannel::Stable,
            vec![release("1.9.0"), release("1.10.0"), release("1.2.0")],
        );

        assert_eq!(update.unwrap().version, version("1.10.0"));
    }

    #[test]
    fn ignores_draft_releases() {
        let mut draft = release("2.0.0");
        draft.draft = true;

        assert!(select_update(&version("1.0.0"), UpdateChannel::Stable, vec![draft],).is_none());
    }

    #[test]
    fn ignores_missing_installer() {
        let mut invalid = release("2.0.0");
        invalid.assets.clear();

        assert!(select_update(&version("1.0.0"), UpdateChannel::Stable, vec![invalid],).is_none());
    }

    #[test]
    fn stable_release_replaces_release_candidate() {
        let update = select_update(
            &version("1.0.0-rc.1"),
            UpdateChannel::Stable,
            vec![release("1.0.0")],
        );

        assert_eq!(update.unwrap().version, version("1.0.0"));
    }

    #[test]
    fn ignores_invalid_version_tags() {
        let mut invalid = release("2.0.0");
        invalid.tag_name = "invalid".into();

        assert!(select_update(&version("1.0.0"), UpdateChannel::Stable, vec![invalid],).is_none());
    }

    #[test]
    fn handles_empty_release_list() {
        assert!(select_update(&version("1.0.0"), UpdateChannel::Stable, vec![],).is_none());
    }

    #[test]
    #[ignore = "Requires internet access"]
    fn live_update_check() {
        let result = check_for_updates(UpdateChannel::Stable);

        println!("{result:#?}");

        assert!(result.is_ok());
    }
}
