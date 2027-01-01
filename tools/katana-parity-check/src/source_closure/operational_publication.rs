use super::operational_publication_materialized::{MaterializedSnapshot, precheck_snapshot};
use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
use std::fs;
use std::path::{Path, PathBuf};

use super::operational_input::SourceClosureInput;
use super::operational_loader::VerifiedSourceClosureInput;

use self::relocation::canonical_publication_input;
use self::transaction::{publish_transaction, verify_existing};

#[path = "operational_publication/relocation.rs"]
mod relocation;
#[path = "operational_publication/transaction.rs"]
mod transaction;

pub(super) fn publish(
    staging: &Path,
    input_path: &Path,
    verified: &VerifiedSourceClosureInput,
    artifact_dir: &Path,
) -> Result<PathBuf, String> {
    super::operational_staging::validate_validation_receipt(staging, input_path)?;
    let snapshot = precheck_snapshot(staging)?;
    let context = semantic::ValidationContext::new()?;
    let destination = artifact_dir
        .join("v0-1-0/source-closure-input")
        .join(&verified.input().root.katana_revision);
    let original: SourceClosureInput =
        serde_json::from_slice(&fs::read(input_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if original.canonical_json_bytes()? != verified.input().canonical_json_bytes()? {
        return Err("publication input changed from original verified capture".into());
    }
    let candidate = canonical_publication_input(verified.input())?;
    if destination.is_dir() {
        verify_existing(&destination, staging, &candidate)?;
        let existing = MaterializedSnapshot::read(&destination.join("artifacts"))?;
        let proof = existing.check_semantic(verified.input(), &context)?;
        snapshot.verify_copy(&existing)?;
        existing.verify_proof(&proof)?;
        return Ok(destination);
    }
    let proof = snapshot.check_semantic(verified.input(), &context)?;
    publish_transaction(staging, &candidate, verified, artifact_dir, |temporary| {
        let copied = MaterializedSnapshot::read(&temporary.join("artifacts"))?;
        snapshot.verify_copy(&copied)?;
        copied.verify_proof(&proof)?;
        Ok(())
    })
}

#[cfg(test)]
pub(in crate::source_closure) fn publish_noncanonical_transaction_for_test(
    staging: &Path,
    input_path: &Path,
    verified: &VerifiedSourceClosureInput,
    artifact_dir: &Path,
) -> Result<PathBuf, String> {
    publish_noncanonical_transaction_with_check_for_test(
        staging,
        input_path,
        verified,
        artifact_dir,
        |_| Ok(()),
    )
}

#[cfg(test)]
pub(in crate::source_closure) fn publish_noncanonical_transaction_with_check_for_test(
    staging: &Path,
    input_path: &Path,
    verified: &VerifiedSourceClosureInput,
    artifact_dir: &Path,
    before_rename: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    super::operational_staging::validate_validation_receipt(staging, input_path)?;
    let candidate = canonical_publication_input(verified.input())?;
    publish_transaction(staging, &candidate, verified, artifact_dir, before_rename)
}

#[cfg(test)]
#[path = "operational_publication_semantic_tests.rs"]
mod semantic_tests;
