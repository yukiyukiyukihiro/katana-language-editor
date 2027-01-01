use std::collections::{BTreeSet, VecDeque};
use std::fs;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::actual_reference::ActualReferenceVerifier;
use crate::source_closure::fixed_reference::create_test_fixed_reference_checkout;
use crate::source_closure::generator::{DEFAULT_SEED_PATH, operational_fixture};
use crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier;
use crate::source_closure::profile_validation::materialize_profiles;
use crate::source_closure::scan_state::ScanState;

#[test]
fn branch_catalog_uses_authenticated_sdk_bytes_after_owned_source_changes() -> Result<(), String> {
    let fixture = operational_fixture("sdk-branch-catalog").map_err(|error| error.to_string())?;
    let loaded = SourceClosureInputLoaderVerifier::load(&fixture.input_json);
    let cleanup = fs::remove_dir_all(&fixture.root)
        .map_err(|error| format!("operational fixture cleanup failed: {error}"));
    let verified = loaded?;
    cleanup?;

    let owned = FixtureBuilder::root().map_err(|error| error.to_string())?;
    let checkout = owned.path().join("katana");
    create_test_fixed_reference_checkout(&checkout)?;
    let root = checkout
        .canonicalize()
        .map_err(|error| format!("owned checkout canonicalize failed: {error}"))?;
    let binding = ActualReferenceVerifier::bind(&verified, &root)?;
    let state = scan_owned_sdk_sources(&binding, &root)?;
    let profiles = materialize_profiles(&verified)?;
    let manifest_root = verified.input().root.to_manifest_root();
    let original = authenticated_catalog(&manifest_root, &state, &profiles, &binding)?;
    assert_catalog_has_branches(&original);
    assert_owned_source_mutation_rejected(&root, &manifest_root, &state, &profiles)?;
    assert_authenticated_catalog_matches_source(
        original,
        manifest_root,
        &state,
        &profiles,
        &binding,
    )
}

fn assert_catalog_has_branches(
    catalog: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) {
    assert!(
        !catalog.branches.is_empty(),
        "fixture must contain branches"
    );
}

fn authenticated_catalog(
    manifest_root: &crate::source_closure::ManifestRoot,
    state: &ScanState,
    profiles: &[crate::source_closure::profile_model::ProfileRecord],
    binding: &crate::source_closure::actual_reference::ActualReferenceBinding<'_>,
) -> Result<crate::source_closure::artifact_model::BranchCatalogArtifact, String> {
    crate::source_closure::branch_catalog::materialize_authenticated_branch_catalog(
        manifest_root.clone(),
        state,
        profiles,
        binding,
    )
}

fn scan_owned_sdk_sources(
    binding: &crate::source_closure::actual_reference::ActualReferenceBinding<'_>,
    root: &std::path::Path,
) -> Result<ScanState, String> {
    let mut state = ScanState::default();
    let mut discovered = VecDeque::from([root.join(DEFAULT_SEED_PATH)]);
    let mut seen = BTreeSet::new();
    while let Some(path) = discovered.pop_front() {
        super::source(binding, path, &mut state, &mut discovered, &mut seen)?;
    }
    assert_eq!(
        state.files.len(),
        3,
        "all captured toggle sources must scan"
    );
    state.finalize_unscanned_targets();
    Ok(state)
}

fn assert_owned_source_mutation_rejected(
    root: &std::path::Path,
    manifest_root: &crate::source_closure::ManifestRoot,
    state: &ScanState,
    profiles: &[crate::source_closure::profile_model::ProfileRecord],
) -> Result<(), String> {
    fs::write(
        root.join("crates/katana-ui/src/widgets/toggle/ui.rs"),
        "pub fn short() {}\n",
    )
    .map_err(|error| format!("owned source mutation failed: {error}"))?;
    let diagnostic = crate::source_closure::branch_catalog::materialize_branch_catalog(
        manifest_root.clone(),
        state,
        profiles,
        root,
    );
    assert!(
        diagnostic.is_err(),
        "filesystem reader must reject stale spans"
    );
    Ok(())
}

fn assert_authenticated_catalog_matches_source(
    original: crate::source_closure::artifact_model::BranchCatalogArtifact,
    manifest_root: crate::source_closure::ManifestRoot,
    state: &ScanState,
    profiles: &[crate::source_closure::profile_model::ProfileRecord],
    binding: &crate::source_closure::actual_reference::ActualReferenceBinding<'_>,
) -> Result<(), String> {
    let authenticated =
        crate::source_closure::branch_catalog::materialize_authenticated_branch_catalog(
            manifest_root,
            state,
            profiles,
            binding,
        )?;
    let original_json = serde_json::to_value(original)
        .map_err(|error| format!("original catalog serialization failed: {error}"))?;
    let authenticated_json = serde_json::to_value(authenticated)
        .map_err(|error| format!("authenticated catalog serialization failed: {error}"))?;
    assert_eq!(authenticated_json, original_json);
    Ok(())
}
