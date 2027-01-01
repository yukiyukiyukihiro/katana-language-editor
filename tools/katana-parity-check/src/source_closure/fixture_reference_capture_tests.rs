use super::super::*;

#[test]
fn complete_three_profile_raw_fixture_verifies_and_materializes() -> TestResult {
    let fixture = fixture("valid")?;
    let verified = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    assert_eq!(verified.identity_fingerprint().len(), 71);
    let prepared = string_result(SourceClosureMaterializer::materialize_partial_fixture(
        &verified,
        &fixture.katana_root,
        &fixture.root.join("artifacts"),
    ))?;
    let published_bytes = prepared.source.publication_bytes()?;
    let output: crate::source_closure::model::SourceClosureArtifact =
        serde_json::from_slice(&published_bytes)?;
    assert_canonical_publication(&published_bytes, &output)?;
    let leaf_manifest = prepared.leaf;
    assert_partial_scope(&fixture.root, &leaf_manifest)?;
    assert_output_capture(&output)?;
    let branch_catalog = prepared.branches;
    assert_branch_capture(&branch_catalog);
    let action_origins = prepared.actions;
    assert_action_capture(&action_origins);
    assert!(leaf_manifest.leafs.is_empty());
    let sdk = crate::source_closure::fixed_reference::SdkSourceRoot::open(&fixture.katana_root)?;
    crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::admission::verify_capture_mutations(
        verified.input(), &output, &sdk)?;
    cleanup_dir(fixture.root)?;
    Ok(())
}

fn assert_canonical_publication(
    published_bytes: &[u8],
    output: &crate::source_closure::model::SourceClosureArtifact,
) -> TestResult {
    assert_eq!(published_bytes, output.publication_bytes()?);
    Ok(())
}

fn assert_partial_scope(
    fixture_root: &Path,
    leaf_manifest: &crate::source_closure::model::LeafManifestArtifact,
) -> TestResult {
    assert!(!fixture_root.join("artifacts").exists());
    assert!(matches!(
        leaf_manifest.canonical_binding.source_anchors,
        crate::source_closure::source_anchor_binding::SourceAnchorEvidence::NotCaptured { .. }
    ));
    assert!(!leaf_manifest.canonical_binding.branch_scopes.is_captured());
    assert!(
        leaf_manifest
            .canonical_binding
            .release_completeness_errors()
            .iter()
            .any(|error| error.contains("branch scopes were not captured"))
    );
    assert!(
        !leaf_manifest
            .canonical_binding
            .release_completeness_errors()
            .is_empty()
    );
    Ok(())
}

fn assert_output_capture(
    output: &crate::source_closure::model::SourceClosureArtifact,
) -> TestResult {
    assert_eq!(output.profiles.len(), 3);
    assert!(
        output
            .files
            .iter()
            .any(|file| file.path == "crates/katana-ui/src/widgets/toggle/mod.rs")
    );
    let mut edges = output
        .files
        .iter()
        .flat_map(|file| file.incoming_edges.iter());
    assert!(edges.any(|edge| { edge.kind == "module" && edge.to_path.as_deref().is_some() }));
    assert!(
        output.unresolved_edges.iter().any(|edge| {
            edge.kind == "use"
                && edge.to_path.is_none()
                && !edge.span.trim().is_empty()
                && edge.to_symbol.as_deref().is_some_and(|reason| {
                    reason.contains("glob import is intentionally unresolved")
                })
        }),
        "glob imports must remain explicit unresolved closure edges"
    );
    Ok(())
}

fn assert_branch_capture(branch_catalog: &crate::source_closure::model::BranchCatalogArtifact) {
    assert!(
        branch_catalog
            .branches
            .iter()
            .all(|branch| branch.outcomes.is_empty())
    );
    assert_eq!(
        branch_catalog.unclassified_branch_ids.len(),
        branch_catalog.branches.len()
    );
}

fn assert_action_capture(action_origins: &crate::source_closure::model::ActionOriginsArtifact) {
    assert!(action_origins.actions.is_empty());
    assert!(action_origins.unresolved_action_origins.is_empty());
}
