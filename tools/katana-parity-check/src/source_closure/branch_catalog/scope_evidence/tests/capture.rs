use super::test_support::from_sources;
use crate::source_closure::{
    branch_catalog::scope_evidence::BranchScopeEvidence, fingerprint::sha256_hex,
    fixed_reference::fixed_reference_root, operational_input::FIXED_KATANA_REVISION,
    operational_process::git_output,
};

#[test]
fn captures_and_validates_actual_fixed_git_source_with_synthetic_profile_authority()
-> Result<(), String> {
    let root = fixed_reference_root()?;
    let path = "crates/katana-ui/src/widgets/toggle/ui.rs";
    let source_path = root.join(path);
    let blob = git_output(root, &["show", &format!("{FIXED_KATANA_REVISION}:{path}")])?;
    let disk = std::fs::read(&source_path).map_err(|error| error.to_string())?;
    assert_eq!(disk, blob, "fixed checkout must equal its Git blob");
    assert!(
        std::fs::metadata(&source_path)
            .map_err(|error| error.to_string())?
            .permissions()
            .readonly()
    );
    let text = std::str::from_utf8(&blob).map_err(|error| error.to_string())?;
    let branchless_path = "crates/katana-ui/src/widgets/toggle/types.rs";
    let branchless_blob = git_output(
        root,
        &[
            "show",
            &format!("{FIXED_KATANA_REVISION}:{branchless_path}"),
        ],
    )?;
    let branchless_text =
        std::str::from_utf8(&branchless_blob).map_err(|error| error.to_string())?;
    let (fixture, state) = from_sources(root, &[(path, text), (branchless_path, branchless_text)])?;
    let file = fixture
        .source
        .files
        .iter()
        .find(|file| file.path == path)
        .ok_or("Git source absent")?;
    assert_eq!(file.sha256, sha256_hex(&blob));
    assert!(
        fixture
            .branches
            .branches
            .iter()
            .all(|branch| branch.file != branchless_path)
    );
    assert!(!fixture.branches.branches.is_empty());
    assert!(state.edges.iter().any(|edge| edge.kind == "if"));
    assert!(fixture.source.source_derived_native_target.is_none());

    let evidence = BranchScopeEvidence::capture(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &state,
        root,
    )?;
    assert!(evidence.is_captured());
    let BranchScopeEvidence::Captured { catalog } = &evidence else {
        return Err("fixed Git capture did not produce a catalog".into());
    };
    assert_eq!(catalog.files.len(), 2);
    let file = catalog
        .files
        .iter()
        .find(|file| file.path == branchless_path)
        .ok_or("branchless Git source absent")?;
    assert_eq!(file.source_utf8.as_bytes(), branchless_blob);
    assert_eq!(file.sha256, sha256_hex(&branchless_blob));
    evidence.validate(&fixture.source, &fixture.bytes, &fixture.branches)?;
    assert_eq!(
        std::fs::read(&source_path).map_err(|error| error.to_string())?,
        disk
    );
    Ok(())
}

#[test]
fn capture_rejects_canonical_hash_drift_and_duplicate_scan_edge_ids() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let path = "crates/katana-ui/src/widgets/toggle/ui.rs";
    let blob = git_output(root, &["show", &format!("{FIXED_KATANA_REVISION}:{path}")])?;
    let text = std::str::from_utf8(&blob).map_err(|error| error.to_string())?;
    let (fixture, mut state) = from_sources(root, &[(path, text)])?;
    let mut changed = fixture.source.clone();
    changed.files[0].sha256 = sha256_hex(b"forged canonical bytes");
    let bytes = changed.publication_bytes()?;
    let error = BranchScopeEvidence::capture(&changed, &bytes, &fixture.branches, &state, root)
        .err()
        .ok_or("capture accepted canonical hash differing from Git blob")?;
    assert!(
        error.contains("Git source differs from canonical file"),
        "{error}"
    );

    state
        .edges
        .push(state.edges.first().ok_or("scan has no edge")?.clone());
    let error = BranchScopeEvidence::capture(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &state,
        root,
    )
    .err()
    .ok_or("capture accepted duplicate scan edge IDs")?;
    assert!(error.contains("duplicate edge IDs"), "{error}");
    Ok(())
}
