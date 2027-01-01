use std::path::Path;

use super::{CliOptions, ImmutableMappingInputs, sha256_hex};

pub(super) fn copy_source_inputs(
    options: &CliOptions,
    inputs: &ImmutableMappingInputs,
    staging: &Path,
) -> Result<(), String> {
    let source = read_regular(Path::new(options.one("source-closure")?))?;
    if sha256_hex(&source) != inputs.source_sha256 {
        return Err("source closure changed while preparing consumer join".into());
    }
    write_bytes(&staging.join("source-closure.json"), &source)?;
    write_bytes(
        &staging.join("branch-catalog.json"),
        &read_regular(Path::new(options.one("branches")?))?,
    )?;
    let parent = Path::new(options.one("input")?)
        .parent()
        .ok_or("leaf manifest has no parent")?;
    for name in [
        "action-origins.json",
        "context-menu-target-manifest.json",
        "source-derived-native-target.json",
    ] {
        let path = parent.join(name);
        match std::fs::symlink_metadata(&path) {
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound
                    && name != "action-origins.json" => {}
            _ => write_bytes(&staging.join(name), &read_regular(&path)?)?,
        }
    }
    Ok(())
}

pub(super) fn read_regular(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!(
            "consumer join requires a regular source file: {}",
            path.display()
        ));
    }
    std::fs::read(path).map_err(|error| error.to_string())
}

pub(super) fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| error.to_string())?;
    file.write_all(bytes).map_err(|error| error.to_string())
}
