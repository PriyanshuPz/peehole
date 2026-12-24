use std::time::Duration;

use semver::Version;

use crate::{
    error::{AppError, AppResult},
    models::settings::UpdateChannel,
    version::APP_VERSION,
};

use super::release::{AvailableUpdate, GitHubRelease};

const RELEASES_URL: &str = "https://api.github.com/repos/priyanshupz/peehole/releases?per_page=100";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

pub fn check_for_updates(channel: UpdateChannel) -> AppResult<Option<AvailableUpdate>> {
    let current = Version::parse(APP_VERSION).map_err(AppError::InvalidAppVersion)?;

    tracing::debug!(
        current_version = %current,
        channel = channel.label(),
        "Checking for updates"
    );

    let config = ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .https_only(true)
        .build();

    let agent: ureq::Agent = config.into();

    let releases: Vec<GitHubRelease> = agent
        .get(RELEASES_URL)
        .header("User-Agent", concat!("PeeHole/", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .map_err(AppError::UpdateRequest)?
        .body_mut()
        .read_json()
        .map_err(AppError::InvalidReleaseResponse)?;

    tracing::debug!(release_count = releases.len(), "Release metadata received");

    let update = select_update(&current, channel, releases);

    match &update {
        Some(update) => {
            tracing::info!(
                current_version = %current,
                available_version = %update.version,
                channel = channel.label(),
                "Application update available"
            );
        }

        None => {
            tracing::debug!(
                current_version = %current,
                channel = channel.label(),
                "No eligible application update available"
            );
        }
    }

    Ok(update)
}

pub fn select_update(
    current: &Version,
    channel: UpdateChannel,
    releases: Vec<GitHubRelease>,
) -> Option<AvailableUpdate> {
    releases
        .into_iter()
        .filter_map(|release| {
            if release.draft {
                tracing::trace!(
                    tag = %release.tag_name,
                    "Ignoring draft release"
                );

                return None;
            }

            let version = match release.version() {
                Ok(version) => version,

                Err(error) => {
                    tracing::debug!(
                        tag = %release.tag_name,
                        error = %error,
                        "Ignoring invalid release version"
                    );

                    return None;
                }
            };

            if channel == UpdateChannel::Stable && (release.prerelease || !version.pre.is_empty()) {
                tracing::trace!(
                    version = %version,
                    "Ignoring prerelease on stable channel"
                );

                return None;
            }

            if version.cmp_precedence(current).is_le() {
                tracing::trace!(
                    version = %version,
                    "Ignoring current or older release"
                );

                return None;
            }

            match release.into_update() {
                Ok(update) => Some(update),

                Err(error) => {
                    tracing::warn!(
                        version = %version,
                        code = error.code(),
                        error = %error,
                        "Ignoring invalid release"
                    );

                    None
                }
            }
        })
        .max_by(|a, b| a.version.cmp_precedence(&b.version))
}
