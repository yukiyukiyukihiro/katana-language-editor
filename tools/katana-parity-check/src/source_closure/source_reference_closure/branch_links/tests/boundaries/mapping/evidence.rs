#![cfg(test)]

use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::{EvidenceRef, SourceClosureInput},
};
use std::path::Path;

pub(super) fn write(
    directory: &Path,
    path: &str,
    bytes: &[u8],
    runner: &str,
    command: &str,
) -> Result<EvidenceRef, String> {
    let destination = directory.join(path);
    let parent = destination
        .parent()
        .ok_or("source evidence parent missing")?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    std::fs::write(destination, bytes).map_err(|error| error.to_string())?;
    Ok(EvidenceRef {
        capture_id: format!("run::fixture::{path}"),
        path: path.into(),
        sha256: sha256_hex(bytes),
        command_or_source: command.into(),
        runner_label: runner.into(),
        exit_status: 0,
    })
}

pub(super) fn source_universe(
    input: &mut SourceClosureInput,
    directory: &Path,
) -> Result<(), String> {
    /* WHY: canonical core admissionはchecker所有の原本bytesを要求し、短縮unit文書では成立しない。 */
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/v0-1-0-katana-editor-source-universe.md"
    ));
    let path = input.root.evidence.source_universe.path.clone();
    input.root.evidence.source_universe = write(
        directory,
        &path,
        bytes,
        "read-only-local-source",
        "docs/v0-1-0-katana-editor-source-universe.md",
    )?;
    input.root.source_universe_fingerprint = input.root.evidence.source_universe.sha256.clone();
    Ok(())
}
