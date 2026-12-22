# Installation

PeeHole is distributed for Windows x64. Windows 10 and 11 are intended targets; compatibility with individual builds may vary.

Download from the [official releases page](https://github.com/priyanshupz/peehole/releases/latest).

## Installer

Run `PeeHole-v<VERSION>-windows-x64-setup.exe`. The default installation is per-user under `%LOCALAPPDATA%\Programs\PeeHole` and does not normally require administrator privileges. Desktop shortcuts and launch on startup are optional installer tasks.

## Portable ZIP

Extract `PeeHole-v<VERSION>-windows-x64-portable.zip` into a folder you can write to, then run `PeeHole.exe`. Portable means no installation is required; settings and workspace data still use Windows application data directories.

## Verify a download

Download SHA256SUMS.txt from the same release. In PowerShell, run `Get-FileHash -Algorithm SHA256 <path-to-downloaded-file>` (replace the placeholder with the actual path) and compare the hash with the matching filename in the manifest. A matching hash is an integrity check, not independent publisher authentication.

## Updating

Check Settings > About for updates. For now, exit PeeHole completely, download the newer installer and run it over the existing installation. For portable builds, extract the new ZIP into a separate folder. Back up workspace and settings before upgrading. Automatic installation is not yet available.

## Uninstalling

Exit PeeHole and uninstall through Windows Settings > Apps. For portable builds, remove the extracted application folder. Local workspace and settings may remain; back them up before manually deleting application data.
