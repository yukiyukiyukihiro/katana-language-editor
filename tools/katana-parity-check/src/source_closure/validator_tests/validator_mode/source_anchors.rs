use super::super::{
    ArtifactValidationMode, BranchCatalogArtifact, LeafManifestArtifact, SourceClosureArtifact,
    SourceClosureArtifactValidator, TestResult, complete_artifacts, read_artifact, unique_temp_dir,
    validation_error_message, write_file,
};
use crate::source_closure::source_anchor_binding::SourceAnchorEvidence;

#[test]
fn captured_anchor_partial_scope_fixture_is_diagnostic_not_release_complete() -> TestResult {
    let dir = unique_temp_dir("katana-parity-source-closure-canonical-integrity")?;
    let paths = complete_artifacts(&dir)?;
    let source: SourceClosureArtifact = read_artifact(&paths.source_closure)?;
    let source_bytes = std::fs::read(&paths.source_closure)?;
    assert_eq!(source_bytes, source.publication_bytes()?);
    let branches: BranchCatalogArtifact = read_artifact(&paths.branch_catalog)?;
    let leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    assert!(matches!(
        leaf.canonical_binding.source_anchors,
        SourceAnchorEvidence::Captured { .. }
    ));
    assert!(!leaf.canonical_binding.branch_scopes.is_captured());
    assert!(
        leaf.canonical_binding
            .release_completeness_errors()
            .iter()
            .any(|error| error.contains("branch scopes were not captured"))
    );
    leaf.canonical_binding
        .validate_with_source_closure_bytes(&source, &branches, &source_bytes)?;
    let mut tampered_source_bytes = source_bytes.clone();
    tampered_source_bytes.push(b' ');
    assert!(
        leaf.canonical_binding
            .validate_with_source_closure_bytes(&source, &branches, &tampered_source_bytes)
            .is_err()
    );
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn release_validator_unconditionally_rejects_not_captured_source_anchors() -> TestResult {
    let dir = unique_temp_dir("kle-not-captured-source-anchors")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf.canonical_binding.source_anchors = SourceAnchorEvidence::NotCaptured {
        reason: "fixture capture intentionally omitted".into(),
    };
    write_file(&paths.leaf_manifest, &leaf)?;

    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "not_captured anchors must reject release")?;
    assert!(message.contains("canonical binding source anchors were not captured"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
