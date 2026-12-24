# Security policy

## Reporting a vulnerability

Do not post exploitable security vulnerabilities, credentials or private user data in public issues. Use the repository's [Security tab](https://github.com/priyanshupz/peehole/security) and its private vulnerability reporting option if enabled. If it is unavailable, contact the maintainer privately through a verified contact channel on their GitHub profile.

Include the affected version, Windows version, impact and enough information to reproduce the issue safely. Avoid attaching real workspace contents.

## Supported versions

Use the latest stable release when possible. Preview builds are intended for testing. There is no guaranteed security maintenance period for older versions.

## Local data and updates

PeeHole stores file references and text snippets locally. Do not treat the workspace as an encrypted secrets vault. Update checks contact GitHub. Download releases from the official repository. SHA-256 checksums detect mismatches but do not independently authenticate the publisher. Automatic installation is not yet implemented.
