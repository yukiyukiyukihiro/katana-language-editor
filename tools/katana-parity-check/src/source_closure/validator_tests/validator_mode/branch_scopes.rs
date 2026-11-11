use super::{
    ArtifactValidationMode, LeafManifestArtifact, SourceClosureArtifactValidator, TestResult,
    complete_artifacts, read_artifact, unique_temp_dir, validation_error_message, write_file,
};
use crate::source_closure::branch_catalog::BranchScopeEvidence;

#[test]
fn public_validator_rejects_missing_branch_scopes() -> TestResult {
    let dir = unique_temp_dir("kle-missing-branch-scopes")?;
    let paths = complete_artifacts(&dir)?;
    let leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    let mut value = serde_json::to_value(leaf)?;
    value["canonical_binding"]
        .as_object_mut()
        .ok_or("canonical binding must be an object")?
        .remove("branch_scopes");
    write_file(&paths.leaf_manifest, &value)?;
    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "missing branch scopes must reject release")?;
    assert!(message.contains("missing field `branch_scopes`"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn public_validator_rejects_v2_before_release_admission() -> TestResult {
    let dir = unique_temp_dir("kle-v2-branch-scopes")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf.canonical_binding.source_analysis_revision = "kle.source-analysis.v2".into();
    write_file(&paths.leaf_manifest, &leaf)?;
    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "v2 must reject release")?;
    assert!(message.contains("unsupported source analysis revision: kle.source-analysis.v2"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn release_validator_rejects_not_captured_branch_scopes() -> TestResult {
    let dir = unique_temp_dir("kle-not-captured-branch-scopes")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf.canonical_binding.branch_scopes = BranchScopeEvidence::NotCaptured {
        reason: "partial validator fixture has no authenticated branch-scope catalog".into(),
    };
    write_file(&paths.leaf_manifest, &leaf)?;
    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message =
        validation_error_message(result, "not_captured branch scopes must reject release")?;
    assert!(message.contains("canonical binding branch scopes were not captured"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[path = "source_anchors.rs"]
mod source_anchors;
