#[path = "kle_release_evidence_tests_support.rs"]
mod support;
use std::collections::BTreeSet;
use std::fs;
use support::*;

use super::validate_integrity;
use crate::capability_manifest::capability_manifest_test_fixtures::{
    FixtureBuilder, FixtureDirectory,
};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::kle_release_evidence::{
    BeforeAfterFiles, CANONICAL_PROFILE_IDS, EvidenceFile, KleReleaseEvidence, LeafEvidenceRecord,
    OpaqueTransitOutcome, PublicKucReceipt, ReleaseProfile,
};

#[path = "kle_release_evidence_tests/binding.rs"]
mod binding;
#[path = "kle_release_evidence_tests/functional_index.rs"]
mod functional_index;
#[path = "kle_release_evidence_tests/outcome.rs"]
mod outcome;

#[test]
fn rejects_schema_profile_coverage_and_unsafe_paths() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let mut candidate = evidence(&fixture)?;
    candidate.schema_version = "2".to_string();
    failure(
        validate_integrity(fixture.path(), &candidate),
        "schema must equal",
    )?;

    let mut candidate = evidence(&fixture)?;
    candidate.records.pop();
    failure(
        validate_integrity(fixture.path(), &candidate),
        "does not cover every canonical profile",
    )?;

    for path in ["../outside", "trace\\before", "C:trace/before"] {
        let mut candidate = evidence(&fixture)?;
        candidate.records[0].opaque_trace.before.relative_path = path.to_string();
        failure(
            validate_integrity(fixture.path(), &candidate),
            "safe relative path",
        )?;
    }
    Ok(())
}

#[test]
fn rejects_tampered_file_and_cross_leaf_stage_reuse() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let mut candidate = evidence(&fixture)?;
    candidate.records[0].media.before.sha256 = sha256_hex(b"not-media");
    failure(
        validate_integrity(fixture.path(), &candidate),
        "file hash does not match",
    )?;

    let mut candidate = evidence(&fixture)?;
    let additional = candidate
        .records
        .iter()
        .cloned()
        .map(|mut record| {
            record.leaf_id = "another-leaf".to_string();
            record
        })
        .collect::<Vec<_>>();
    candidate.records.extend(additional);
    failure(
        validate_integrity(fixture.path(), &candidate),
        "reuses one stage across different leafs",
    )
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_parent_directory() -> Result<(), String> {
    use std::os::unix::fs::symlink;

    let fixture = FixtureBuilder::root()?;
    let evidence = evidence(&fixture)?;
    fs::create_dir(fixture.path().join("outside")).map_err(|error| error.to_string())?;
    fs::write(fixture.path().join("outside/before"), b"before")
        .map_err(|error| error.to_string())?;
    symlink(
        fixture.path().join("outside"),
        fixture.path().join("trace-link"),
    )
    .map_err(|error| error.to_string())?;
    let mut evidence = evidence;
    evidence.records[0].opaque_trace.before.relative_path = "trace-link/before".to_string();
    failure(
        validate_integrity(fixture.path(), &evidence),
        "path contains a symlink",
    )
}
