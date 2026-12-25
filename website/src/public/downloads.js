(() => {
  'use strict';
  const owner = 'PriyanshuPz';
  const repo = 'stow';
  const origin = 'https://github.com/' + owner + '/' + repo;
  const fallbackTag = document.getElementById('release-heading').textContent.split(' ').pop();

  // The homepage shares the release table but has no version picker.
  const $ = id => document.getElementById(id);
  const select = $('version-select') || document.createElement('select');
  const status = $('release-status') || document.createElement('p');
  const validTag = /^v([1-9]\d*)\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

  // These filenames match the Windows release workflow.
  const assetNames = tag => ({
    setup: 'Stow-' + tag + '-windows-x64-setup.exe',
    portable: 'Stow-' + tag + '-windows-x64-portable.zip',
    checksum: 'SHA256SUMS.txt',
    signature: 'SHA256SUMS.sig'
  });
  const formatSize = bytes => Number.isFinite(bytes) && bytes > 0 ? (bytes / 1000000).toFixed(1) + ' MB' : '';

  const setLink = (id, asset, sizeId) => {
    const link = $(id);
    if (asset) {
      link.href = asset.browser_download_url;
      link.removeAttribute('aria-disabled');
      link.removeAttribute('tabindex');
    } else {
      link.removeAttribute('href');
      link.setAttribute('aria-disabled', 'true');
      link.tabIndex = -1;
    }
    if (sizeId) {
      const size = $(sizeId);
      size.textContent = asset ? formatSize(asset.size) : '';
      size.hidden = !size.textContent;
    }
  };

  function render(release) {
    const tag = release.tag_name;
    const names = assetNames(tag);
    const getAsset = key => release.assets.find(a =>
      a.name === names[key] &&
      a.state === 'uploaded' &&
      a.browser_download_url === origin + '/releases/download/' + tag + '/' + names[key]
    );
    $('release-heading').textContent = 'Stow ' + tag;
    $('release-type').textContent = release.prerelease ? 'Prerelease' : 'Stable release';
    const date = new Date(release.published_at);
    $('release-date').hidden = !Number.isFinite(date.getTime());
    const options = { year: 'numeric', month: 'short', day: 'numeric' };
    $('release-date').textContent = Number.isFinite(date.getTime())
      ? date.toLocaleDateString(undefined, options)
      : '';

    setLink('setup-link', getAsset('setup'), 'setup-size');
    setLink('portable-link', getAsset('portable'), 'portable-size');
    setLink('checksum-link', getAsset('checksum'));
    setLink('signature-link', getAsset('signature'));
    $('notes-link').href = origin + '/releases/tag/' + tag;
    status.textContent = release.prerelease
      ? 'This is a prerelease for testing. Downloads are served directly from the published release assets.'
      : 'Downloads are served directly from the published release assets.';
  }

  function unavailable(message) {
    status.textContent = message;
    select.disabled = true;
    for (const id of ['setup-link', 'portable-link', 'checksum-link', 'signature-link']) setLink(id, null);
    $('release-heading').textContent = 'Downloads not yet available';
    $('release-type').textContent = 'Release status';
    $('notes-link').href = origin + '/releases';
    for (const id of ['setup-size', 'portable-size', 'release-date']) $(id).hidden = true;
  }

  // Only show releases with a Windows package hosted by this repository.
  function hasWindowsPackage(release) {
    const { draft, tag_name: tag, assets } = release;
    if (draft || !validTag.test(tag) || !Array.isArray(assets)) return false;

    const names = assetNames(tag);
    const base = origin + '/releases/download/' + tag + '/';
    return assets.some(asset =>
      asset.state === 'uploaded' &&
      [names.setup, names.portable].includes(asset.name) &&
      asset.browser_download_url === base + asset.name
    );
  }

  function populateVersions(releases) {
    select.replaceChildren();
    for (const release of releases) {
      const option = document.createElement('option');
      option.value = release.tag_name;
      option.textContent = release.tag_name + (release.prerelease ? ' (prerelease)' : '');
      select.append(option);
    }

    // Prefer the newest stable release. During beta, use the newest candidate.
    const preferred = releases.find(release => !release.prerelease) || releases[0];
    select.value = preferred.tag_name;
    render(preferred);
    select.disabled = releases.length < 2;

    select.addEventListener('change', () => {
      const selected = releases.find(release => release.tag_name === select.value);
      if (selected) render(selected);
    });
  }

  async function load() {
    const url = 'https://api.github.com/repos/' + owner + '/' + repo + '/releases?per_page=50';
    try {
      const response = await fetch(url, {
        headers: { Accept: 'application/vnd.github+json' },
        signal: AbortSignal.timeout(9000)
      });
      if (!response.ok) throw new Error('Release listing temporarily unavailable');

      const data = await response.json();
      if (!Array.isArray(data)) throw new Error('Unexpected release data');

      const releases = data.filter(hasWindowsPackage);
      releases.sort((a, b) => Date.parse(b.published_at) - Date.parse(a.published_at));

      if (!releases.length) {
        unavailable(
          'No published Stow v1 or later downloads were found. ' +
          'Please check back after a release is published.'
        );
        return;
      }

      populateVersions(releases);
    } catch {
      // The HTML includes working fallback links if the API cannot be reached.
      status.textContent = 'Showing ' + fallbackTag + '. Could not check for newer releases right now.';
    }
  }

  load();
})();
