use std::path::{Path, PathBuf};

use super::checkout::verify_checked_in_input;
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS, ROOT_MANIFEST, SOURCE_UNIVERSE},
    source_roots,
};

pub(super) struct DiagnosticInputs {
    pub(super) paths: Vec<String>,
    pub(super) requirements: Vec<u8>,
    pub(super) universe_sha: String,
    pub(super) aliases_sha: String,
}

pub(super) fn read(katana_root: &Path) -> Result<DiagnosticInputs, String> {
    let docs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let universe = docs.join("v0-1-0-katana-editor-source-universe.md");
    let roots = docs.join("v0-1-0-source-closure-roots.json");
    let requirements = docs.join("v0-1-0-editor-requirements.md");
    let aliases = docs.join("v0-1-0-editor-requirement-source-aliases.json");
    let universe_bytes = checked_file(&universe, "source universe", SOURCE_UNIVERSE)?;
    checked_file(&roots, "source roots", ROOT_MANIFEST)?;
    let requirements = checked_file(&requirements, "requirements", REQUIREMENTS)?;
    let aliases = std::fs::read(aliases)
        .map_err(|error| format!("failed to read checked-in requirement aliases: {error}"))?;
    verify_checked_in_input(
        "requirement source aliases",
        &aliases,
        ALIAS_LEDGER.as_bytes(),
    )?;
    let universe_sha = sha256_hex(&universe_bytes);
    let paths = source_roots::resolve(&roots, &universe, katana_root, &universe_sha)?;
    Ok(DiagnosticInputs {
        paths,
        requirements,
        universe_sha,
        aliases_sha: sha256_hex(&aliases),
    })
}

fn checked_file(path: &Path, label: &str, expected: &str) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("failed to read checked-in {label}: {error}"))?;
    verify_checked_in_input(label, &bytes, expected.as_bytes())?;
    Ok(bytes)
}
