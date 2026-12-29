use std::{io::Write, path::Path};

pub(super) fn canonical_json_bytes<T: serde::Serialize>(
    value: &T,
    name: &str,
) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("failed to serialize {name}: {error}"))?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub(super) fn write_json<T: serde::Serialize>(
    path: &Path,
    value: &T,
    name: &str,
) -> Result<(), String> {
    let bytes = canonical_json_bytes(value, name)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("failed to create {name}: {error}"))?;
    file.write_all(&bytes)
        .map_err(|error| format!("failed to write {name}: {error}"))
}
