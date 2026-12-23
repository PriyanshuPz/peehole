use std::{
    fs::File,
    io::{ErrorKind, Read},
    path::Path,
};

use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};

const HASH_BUFFER_SIZE: usize = 64 * 1024;
const SHA256_DIGEST_LENGTH: usize = 64;

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

pub fn normalize_digest(digest: &str) -> AppResult<String> {
    let digest = digest.trim();

    let digest = digest.strip_prefix("sha256:").unwrap_or(digest);

    if digest.len() != SHA256_DIGEST_LENGTH || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(AppError::InvalidDigest);
    }

    Ok(digest.to_ascii_lowercase())
}

pub fn find_checksum(manifest: &str, filename: &str) -> AppResult<String> {
    let mut found = None;

    for line in manifest.lines() {
        let Some((hash, name)) = line.split_once(char::is_whitespace) else {
            continue;
        };

        let name = name.trim_start();

        let name = name.strip_prefix('*').unwrap_or(name);

        if name != filename {
            continue;
        }

        if found.is_some() {
            return Err(AppError::DuplicateChecksum);
        }

        found = Some(normalize_digest(hash)?);
    }

    found.ok_or(AppError::MissingChecksum)
}

pub fn sha256_file(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; HASH_BUFFER_SIZE];

    loop {
        let count = match file.read(&mut buffer) {
            Ok(count) => count,

            Err(error) if error.kind() == ErrorKind::Interrupted => {
                continue;
            }

            Err(error) => {
                return Err(error.into());
            }
        };

        if count == 0 {
            break;
        }

        hasher.update(&buffer[..count]);
    }

    let digest = hasher.finalize();

    let mut encoded = String::with_capacity(SHA256_DIGEST_LENGTH);

    for &byte in digest.iter() {
        encoded.push(HEX_DIGITS[(byte >> 4) as usize] as char);

        encoded.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }

    Ok(encoded)
}

pub fn verify_file(path: &Path, expected: &str) -> AppResult<()> {
    let expected = normalize_digest(expected)?;

    tracing::debug!("Starting SHA-256 file verification");

    let actual = sha256_file(path)?;

    if actual != expected {
        tracing::debug!(
            expected_digest = %expected,
            actual_digest = %actual,
            "SHA-256 digest mismatch"
        );

        return Err(AppError::ChecksumMismatch);
    }

    tracing::debug!("SHA-256 file verification completed");

    Ok(())
}
