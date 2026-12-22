use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use sha2::{Digest, Sha256};

pub fn normalize_digest(digest: &str) -> Result<String, String> {
    let digest = digest
        .trim()
        .strip_prefix("sha256:")
        .unwrap_or(digest.trim());

    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Invalid SHA256 digest".into());
    }

    Ok(digest.to_ascii_lowercase())
}

pub fn find_checksum(manifest: &str, filename: &str) -> Result<String, String> {
    let mut found = None;

    for line in manifest.lines() {
        let Some((hash, name)) = line.split_once(char::is_whitespace) else {
            continue;
        };

        let name = name.trim_start().trim_start_matches('*');

        if name != filename {
            continue;
        }

        if found.is_some() {
            return Err("Duplicate checksum entry".into());
        }

        found = Some(normalize_digest(hash)?);
    }

    found.ok_or_else(|| format!("Checksum not found for {filename}"))
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let count = file.read(&mut buffer)?;

        if count == 0 {
            break;
        }

        hasher.update(&buffer[..count]);
    }

    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>())
}

pub fn verify_file(path: &Path, expected: &str) -> Result<(), String> {
    let expected = normalize_digest(expected)?;

    let actual = sha256_file(path).map_err(|error| error.to_string())?;

    if actual != expected {
        return Err("Downloaded installer checksum mismatch".into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const HELLO_HASH: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    #[test]
    fn accepts_valid_digest() {
        assert_eq!(normalize_digest(HELLO_HASH).unwrap(), HELLO_HASH);
    }

    #[test]
    fn accepts_github_digest() {
        let digest = format!("sha256:{HELLO_HASH}");

        assert_eq!(normalize_digest(&digest).unwrap(), HELLO_HASH);
    }

    #[test]
    fn rejects_invalid_digest() {
        assert!(normalize_digest("invalid").is_err());
    }

    #[test]
    fn reads_checksum_manifest() {
        let manifest = format!("{HELLO_HASH}  PeeHole.exe\r\n");

        assert_eq!(find_checksum(&manifest, "PeeHole.exe").unwrap(), HELLO_HASH);
    }

    #[test]
    fn rejects_missing_checksum() {
        let manifest = format!("{HELLO_HASH}  Other.exe");

        assert!(find_checksum(&manifest, "PeeHole.exe").is_err());
    }

    #[test]
    fn rejects_duplicate_checksum() {
        let manifest = format!(
            "{HELLO_HASH}  PeeHole.exe\n\
             {HELLO_HASH}  PeeHole.exe\n"
        );

        assert!(find_checksum(&manifest, "PeeHole.exe").is_err());
    }

    #[test]
    fn verifies_valid_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("test.bin");

        fs::write(&path, b"hello").unwrap();

        assert!(verify_file(&path, HELLO_HASH).is_ok());
    }

    #[test]
    fn rejects_corrupted_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("test.bin");

        fs::write(&path, b"corrupted").unwrap();

        assert!(verify_file(&path, HELLO_HASH).is_err());
    }
}
