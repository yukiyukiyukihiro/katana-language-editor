use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs,
    io::{self, Read},
    path::Path,
};

const SHA256_HEX_LENGTH: usize = 64;
const MAX_FILE_BYTES: u64 = super::MAX_FILE_BYTES;

pub(super) fn exact_entries(root: &Path, names: &[&str], dirs: bool) -> io::Result<()> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(invalid("not a regular artifact directory"));
    }
    let mut count = 0;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|name| names.contains(&name))
            || !(if dirs { kind.is_dir() } else { kind.is_file() })
        {
            return Err(invalid(format!("unexpected entry in {}", root.display())));
        }
        count += 1;
    }
    if count != names.len() {
        return Err(invalid(format!("missing entry in {}", root.display())));
    }
    Ok(())
}

pub(super) fn read_verified_json<T: DeserializeOwned>(
    path: &Path,
    digest: &str,
) -> Result<T, Box<dyn Error>> {
    Ok(serde_json::from_slice(&read_verified(path, digest)?)?)
}

pub(super) fn read_verified(path: &Path, expected: &str) -> io::Result<Vec<u8>> {
    read_and_digest(path, Some(expected)).map(|(bytes, _)| bytes)
}

pub(super) fn read_and_digest(
    path: &Path,
    expected: Option<&str>,
) -> io::Result<(Vec<u8>, String)> {
    if expected.is_some_and(|digest| !lowercase_hex(digest, SHA256_HEX_LENGTH)) {
        return Err(invalid("SHA-256 must be lowercase 64hex"));
    }
    let bytes = read_regular(path)?;
    let digest = sha256(&bytes);
    if expected.is_some_and(|expected| expected != digest) {
        return Err(invalid(format!(
            "external artifact digest mismatch for {}",
            path.display()
        )));
    }
    Ok((bytes, digest))
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn read_regular(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(invalid(format!("not a regular file: {}", path.display())));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(invalid("artifact file exceeds bounded read size"));
    }
    Ok(bytes)
}

pub(super) fn lowercase_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
