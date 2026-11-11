use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::operational_input::SourceClosureInput;
use crate::source_closure::operational_loader::VerifiedSourceClosureInput;
use crate::source_closure::operational_output::write_canonical_json;
use crate::source_closure::operational_publication_copy::copy_tree;
use crate::source_closure::operational_publication_fingerprint::{
    evidence_tree_fingerprint_for, evidence_tree_fingerprint_for_staging,
};
use crate::source_closure::operational_publication_materialized::{
    copy_verified_materialized_artifacts, verify_published_materialized_artifacts,
};

pub(super) fn publish_transaction(
    staging: &Path,
    candidate: &SourceClosureInput,
    verified: &VerifiedSourceClosureInput,
    artifact_dir: &Path,
    before_rename: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let (destination, temp) =
        publication_paths(artifact_dir, &verified.input().root.katana_revision)?;
    if destination.is_dir() {
        verify_existing(&destination, staging, candidate)?;
        before_rename(&destination)?;
        verify_relocated_input(&destination, candidate)?;
        return Ok(destination);
    }

    let staging_evidence_hash = evidence_tree_fingerprint_for_staging(staging)?;
    fs::create_dir(&temp)
        .map_err(|error| format!("failed to create publication temporary: {error}"))?;
    let result = (|| {
        write_temporary_publication(staging, candidate, verified, &temp, &staging_evidence_hash)?;
        verify_relocated_input(&temp, candidate)?;
        before_rename(&temp)?;
        verify_relocated_input(&temp, candidate)?;
        fs::rename(&temp, &destination)
            .map_err(|error| format!("failed to atomically publish source-closure input: {error}"))
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&temp);
    }
    result.map(|_| destination)
}

fn publication_paths(artifact_dir: &Path, revision: &str) -> Result<(PathBuf, PathBuf), String> {
    let parent = artifact_dir.join("v0-1-0/source-closure-input");
    fs::create_dir_all(&parent)
        .map_err(|error| format!("failed to create publication parent: {error}"))?;
    let destination = parent.join(revision);
    let temp = parent.join(format!(".{revision}.{}-tmp", unique_suffix()));
    if temp.exists() || destination.exists() && !destination.is_dir() {
        return Err(
            "publication destination is occupied by a non-directory or stale temporary".into(),
        );
    }
    Ok((destination, temp))
}

fn write_temporary_publication(
    staging: &Path,
    candidate: &SourceClosureInput,
    verified: &VerifiedSourceClosureInput,
    temp: &Path,
    staging_evidence_hash: &str,
) -> Result<(), String> {
    copy_tree(&staging.join("profiles"), &temp.join("evidence/profiles"))?;
    copy_tree(
        &staging.join("provenance"),
        &temp.join("evidence/provenance"),
    )?;
    let input_bytes = candidate.canonical_json_bytes()?;
    fs::write(temp.join("source-closure-input.json"), &input_bytes)
        .map_err(|error| format!("failed to write publication input: {error}"))?;
    let evidence_hash = evidence_tree_fingerprint_for(&temp.join("evidence"))?;
    if evidence_hash != staging_evidence_hash {
        return Err("publication evidence does not match staging".into());
    }
    let materialized_artifacts_sha256 = copy_verified_materialized_artifacts(staging, temp)?;
    let receipt = serde_json::json!({
        "schema_version": "1",
        "run_id": capture_run_id(verified)?,
        "katana_revision": &verified.input().root.katana_revision,
        "input_sha256": sha256_hex(&input_bytes),
        "input_identity_fingerprint": verified.identity_fingerprint(),
        "evidence_tree_sha256": evidence_hash,
        "materialized_artifacts_sha256": materialized_artifacts_sha256,
    });
    write_canonical_json(
        &temp.join("validation/input-validation-receipt.json"),
        &receipt,
    )
}

fn verify_relocated_input(
    destination: &Path,
    candidate: &SourceClosureInput,
) -> Result<(), String> {
    let existing =
        crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(
            &destination.join("source-closure-input.json"),
        )?;
    if existing.input().canonical_json_bytes()? != candidate.canonical_json_bytes()? {
        return Err("relocated publication input differs from fixed verified candidate".into());
    }
    Ok(())
}

pub(super) fn verify_existing(
    destination: &Path,
    staging: &Path,
    candidate: &SourceClosureInput,
) -> Result<(), String> {
    verify_relocated_input(destination, candidate)?;
    if evidence_tree_fingerprint_for(&destination.join("evidence"))?
        != evidence_tree_fingerprint_for_staging(staging)?
    {
        return Err("canonical source-closure evidence does not match staging".into());
    }
    verify_published_materialized_artifacts(staging, destination)?;
    Ok(())
}

fn capture_run_id(verified: &VerifiedSourceClosureInput) -> Result<String, String> {
    verified
        .input()
        .root
        .evidence
        .katana_revision
        .capture_id
        .split("::")
        .nth(1)
        .map(str::to_string)
        .ok_or_else(|| "input evidence has no run id".into())
}

fn unique_suffix() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos())
}
