use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};

use crate::error::{AppError, AppResult};

use super::verification::{find_checksum, verify_file};

const PUBLIC_KEY_DER: &[u8] = include_bytes!("../../assets/keys/release-public.der");

const ED25519_DER_PREFIX: &[u8] = &[
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

const PUBLIC_KEY_LENGTH: usize = 32;
const SIGNATURE_LENGTH: usize = 64;

fn parse_public_key(der: &[u8]) -> AppResult<VerifyingKey> {
    let bytes = der
        .strip_prefix(ED25519_DER_PREFIX)
        .ok_or(AppError::InvalidPublicKeyFormat)?;

    let bytes: &[u8; PUBLIC_KEY_LENGTH] = bytes
        .try_into()
        .map_err(|_| AppError::InvalidPublicKeyLength)?;

    VerifyingKey::from_bytes(bytes).map_err(AppError::InvalidPublicKey)
}

fn public_key() -> AppResult<VerifyingKey> {
    parse_public_key(PUBLIC_KEY_DER)
}

fn verify_manifest_with_key(
    key: &VerifyingKey,
    manifest: &[u8],
    signature: &[u8],
) -> AppResult<()> {
    if signature.len() != SIGNATURE_LENGTH {
        return Err(AppError::InvalidReleaseSignatureSize);
    }

    let signature = Signature::from_slice(signature).map_err(AppError::InvalidReleaseSignature)?;

    key.verify_strict(manifest, &signature)
        .map_err(AppError::SignatureVerificationFailed)?;

    Ok(())
}

pub fn verify_manifest(manifest: &[u8], signature: &[u8]) -> AppResult<()> {
    tracing::debug!(
        manifest_size = manifest.len(),
        signature_size = signature.len(),
        "Verifying release manifest authenticity"
    );

    let key = public_key()?;

    verify_manifest_with_key(&key, manifest, signature)?;

    tracing::debug!("Release manifest signature verified");

    Ok(())
}

pub fn verify_installer(installer: &Path, manifest: &[u8], signature: &[u8]) -> AppResult<()> {
    tracing::debug!("Starting installer authenticity verification");

    // Authenticate the original manifest bytes before
    // trusting or parsing any checksum entries.
    verify_manifest(manifest, signature)?;

    let filename = installer
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(AppError::InvalidInstallerFilename)?;

    let manifest = std::str::from_utf8(manifest).map_err(AppError::InvalidChecksumManifest)?;

    let checksum = find_checksum(manifest, filename)?;

    verify_file(installer, &checksum)?;

    tracing::info!("Installer authenticity and integrity verified");

    Ok(())
}
