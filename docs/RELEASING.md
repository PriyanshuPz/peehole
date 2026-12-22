# Releasing PeeHole

Releases are triggered by Git tags matching `v*`. The tag must match the Cargo package version exactly. A version with a prerelease suffix, such as `0.3.0-rc.1`, is published as a prerelease.

## Prepare

Update Cargo.toml, refresh Cargo.lock (for example with `cargo check`), update CHANGELOG.md, and review the third-party license notices. Run formatting, Clippy and tests as described in CONTRIBUTING.md. Commit the changes and ensure CI passes.

## Test distribution

```powershell
.\scripts\package.ps1
```

Verify the installer, portable ZIP and SHA256SUMS.txt in dist. Test fresh installation, upgrading an older version, custom install locations, startup preferences, workspace preservation, portable launch and uninstallation. Use a disposable Windows VM or test account where practical.

## Publish

Example for version 0.3.0 (replace with the actual version):

```powershell
git tag -a v0.3.0 -m "PeeHole v0.3.0"
git push origin v0.3.0
```

The release workflow validates, builds, packages, verifies checksums and publishes the artifacts. Check the workflow result and the release page. Test update detection from an older build. Do not replace binaries under an existing public version; publish a new patch version instead.

Expected assets:

- PeeHole-v0.3.0-windows-x64-setup.exe
- PeeHole-v0.3.0-windows-x64-portable.zip
- SHA256SUMS.txt

Signing and trusted update verification must be established before enabling automatic installer execution. If signing is introduced, generate checksums after signing.
