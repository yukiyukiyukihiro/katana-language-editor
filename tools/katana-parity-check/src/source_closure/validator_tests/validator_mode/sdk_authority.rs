use super::super::{
    ArtifactValidationMode, FixtureBuilder, LeafManifestArtifact, SourceClosureArtifactValidator,
    TestResult, complete_artifacts, read_artifact, validation_error_message, write_file,
};
use crate::source_closure::{ArtifactPaths, source_reference_closure::canonical_bytes};
use std::path::Path;

fn with_open_fixture(
    check: impl FnOnce(&Path, &ArtifactPaths, &[u8], &[u8]) -> TestResult,
) -> TestResult {
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;

    let context = semantic::ValidationContext::new()?;
    let fixture = semantic::tests::OpenFixture::load(&context)?;
    fixture.validated(&context)?;
    let root = FixtureBuilder::root()?;
    let paths = complete_artifacts(root.path())?;
    std::fs::write(&paths.source_closure, &fixture.source_bytes)?;
    write_publication_fixture(&paths.branch_catalog, &fixture.branches)?;
    write_publication_fixture(&paths.leaf_manifest, &fixture.manifest()?)?;
    let bundle = serde_json::to_vec(&serde_json::json!({
        "schema": "kle.consumer-release-evidence.v1", "run_id": "open",
        "source_closure_sha256": crate::source_closure::fingerprint::sha256_hex(&fixture.source_bytes),
        "mapping_sha256": crate::source_closure::fingerprint::sha256_hex(b"unread"),
        "profiles": []
    }))?;
    std::fs::write(&paths.kle_release_evidence, &bundle)?;
    check(root.path(), &paths, &fixture.source_bytes, &bundle)
}

fn write_publication_fixture(path: &Path, value: &impl serde::Serialize) -> TestResult {
    let bytes = canonical_bytes(value).map_err(|error| error.to_string())?;
    std::fs::write(path, bytes)?;
    Ok(())
}

fn assert_open_b_denied(result: Result<(), String>, context: &str) -> TestResult {
    let error = validation_error_message(result, context)?;
    assert!(
        error.contains("semantic publication denied: reviewed_selection_absent"),
        "{error}"
    );
    Ok(())
}

#[test]
fn release_modes_require_sdk_source_authority_but_rc_does_not_claim_it() -> TestResult {
    let fixture = FixtureBuilder::root()?;
    let paths = complete_artifacts(fixture.path())?;
    remove_sdk_authority(&paths.leaf_manifest)?;

    let expected = "leaf-manifest SDK authority: source anchors were not captured";
    for mode in [
        ArtifactValidationMode::KleRelease,
        ArtifactValidationMode::Full,
    ] {
        let result = SourceClosureArtifactValidator::validate_for_mode(&paths, mode);
        let message = validation_error_message(result, "expected SDK authority rejection")?;
        assert!(message.contains(expected), "{message}");
    }
    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Rc);
    let message = validation_error_message(result, "RC should report another fixture issue")?;
    assert!(
        !message.contains("leaf-manifest SDK authority:"),
        "{message}"
    );
    assert!(!message.contains("SDK-authenticated"), "{message}");
    Ok(())
}

fn remove_sdk_authority(path: &std::path::Path) -> TestResult {
    let mut leaf: LeafManifestArtifact = read_artifact(path)?;
    leaf.canonical_binding.source_anchors =
        crate::source_closure::source_anchor_binding::SourceAnchorEvidence::NotCaptured {
            reason: "forced authority omission".into(),
        };
    leaf.canonical_binding.branch_scopes =
        crate::source_closure::branch_catalog::BranchScopeEvidence::NotCaptured {
            reason: "forced authority omission".into(),
        };
    write_file(path, &leaf)?;
    Ok(())
}

#[test]
fn open_semantics_kle_release_mode_reports_dedicated_b_gate() -> TestResult {
    with_open_fixture(|_, paths, _, _| {
        use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
        let before = semantic::observed_baseline_decodes();
        assert_open_b_denied(
            SourceClosureArtifactValidator::validate_for_mode(
                paths,
                ArtifactValidationMode::KleRelease,
            ),
            "open B must reject",
        )?;
        assert_eq!(semantic::observed_baseline_decodes(), before + 1);
        Ok(())
    })
}

#[test]
fn open_semantics_full_mode_reports_dedicated_b_gate() -> TestResult {
    with_open_fixture(|_, paths, _, _| {
        use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
        let before = semantic::observed_baseline_decodes();
        assert_open_b_denied(
            SourceClosureArtifactValidator::validate_for_mode(paths, ArtifactValidationMode::Full),
            "open B must reject",
        )?;
        assert_eq!(semantic::observed_baseline_decodes(), before + 1);
        Ok(())
    })
}

#[test]
fn open_semantics_default_mode_reports_dedicated_b_gate() -> TestResult {
    with_open_fixture(|_, paths, _, _| {
        let error = validation_error_message(
            SourceClosureArtifactValidator::validate(paths),
            "default open B must reject",
        )?;
        assert!(error.contains("semantic publication denied: reviewed_selection_absent"));
        Ok(())
    })
}

#[test]
fn consumer_verifier_rejects_open_semantics_without_reviewed_selection() -> TestResult {
    with_open_fixture(|root, paths, source_bytes, bundle| {
        use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
        let loaded = crate::source_closure::load::LoadedArtifacts::from_paths(paths)?;
        let before = semantic::observed_baseline_decodes();
        let context = semantic::ValidationContext::new()?;
        let denied = crate::source_closure::consumer_release_evidence::ConsumerReleaseEvidenceVerifier::validate_with_context(
            root, &loaded, source_bytes, bundle, &context,
        );
        let error = validation_error_message(denied, "consumer open semantics must reject")?;
        assert!(
            error.contains("reviewed_selection_absent"),
            "unexpected denial: {error}"
        );
        assert_eq!(semantic::observed_baseline_decodes(), before + 1);
        Ok(())
    })
}
