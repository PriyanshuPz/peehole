use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};

use super::verification::{find_checksum, verify_file};

const PUBLIC_KEY_DER: &[u8] = include_bytes!("../../assets/keys/release-public.der");

const ED25519_DER_PREFIX: &[u8] = &[
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

fn public_key() -> Result<VerifyingKey, String> {
    let bytes = PUBLIC_KEY_DER
        .strip_prefix(ED25519_DER_PREFIX)
        .ok_or("Invalid public key format")?;

    let bytes: &[u8; 32] = bytes.try_into().map_err(|_| "Invalid public key length")?;

    VerifyingKey::from_bytes(bytes).map_err(|error| error.to_string())
}

pub fn verify_manifest(manifest: &[u8], signature: &[u8]) -> Result<(), String> {
    let key = public_key()?;

    let signature = Signature::from_slice(signature)
        .map_err(|error| format!("Invalid release signature: {error}"))?;

    key.verify_strict(manifest, &signature)
        .map_err(|_| "Release signature verification failed".into())
}

pub fn verify_installer(installer: &Path, manifest: &[u8], signature: &[u8]) -> Result<(), String> {
    verify_manifest(manifest, signature)?;

    let filename = installer
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid installer filename")?;

    let manifest = std::str::from_utf8(manifest).map_err(|_| "Invalid checksum manifest")?;

    let checksum = find_checksum(manifest, filename)?;

    verify_file(installer, &checksum)
}
