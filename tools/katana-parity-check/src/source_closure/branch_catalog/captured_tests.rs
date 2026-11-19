use std::path::PathBuf;

use super::materialize_captured_branch_catalog;
use crate::{
    capability_manifest::capability_manifest_test_fixtures::{FixtureBuilder, FixtureDirectory},
    source_closure::{
        ast_scan::SourceClosureVisitor, fingerprint::sha256_hex, model::ManifestRoot,
        scan_state::ScanState,
    },
};

const PATH: &str = "source.rs";
const TEXT: &str = "fn emit(flag: bool) {\n    if flag {\n        work();\n    }\n}\n";

struct Fixture {
    _directory: FixtureDirectory,
    path: PathBuf,
    root: ManifestRoot,
    state: ScanState,
    hash: String,
}

fn fixture() -> Result<Fixture, String> {
    let directory = FixtureBuilder::root()?;
    let path = directory.path().join(PATH);
    let hash = sha256_hex(TEXT.as_bytes());
    let mut state = ScanState::default();
    state.record_file(PATH.into(), hash.clone());
    let syntax = syn::parse_file(TEXT).map_err(|error| error.to_string())?;
    SourceClosureVisitor::new(directory.path(), &path, PATH, &mut state, &mut Vec::new())
        .scan_file(&syntax);
    Ok(Fixture {
        root: root()?,
        _directory: directory,
        path,
        state,
        hash,
    })
}

fn root() -> Result<ManifestRoot, String> {
    serde_json::from_value(serde_json::json!({
        "schema_version": "requirement-binding-diagnostic-v1",
        "katana_revision": "unit-test-only",
        "katana_tree_fingerprint": "test-tree",
        "katana_external_ui_fingerprint": "test-external",
        "user_mandated_extensions_fingerprint": "test-extensions",
        "source_universe_fingerprint": "test-universe",
        "requirement_source_aliases_fingerprint": "test-aliases",
        "kle_tree_fingerprint": "test-kle",
        "kuc_tree_fingerprint": "test-kuc",
        "release_profile_matrix_fingerprint": "test-profiles",
        "generator_fingerprint": "test-generator",
        "generated_at_utc": "2026-11-20T00:00:00Z",
        "static_leaf_count": null,
        "expected_leaf_ids": null
    }))
    .map_err(|error| error.to_string())
}

#[test]
fn branch_materialization_uses_zero_source_filesystem_reads() -> Result<(), String> {
    let fixture = fixture()?;
    assert!(!fixture.path.exists());
    let catalog = materialize_captured_branch_catalog(
        fixture.root,
        &fixture.state,
        &[(PATH, &fixture.hash, TEXT)],
    )?;
    assert!(!catalog.branches.is_empty());
    assert!(
        catalog
            .branches
            .iter()
            .any(|branch| branch.condition.contains("work();"))
    );
    assert!(!fixture.path.exists());
    Ok(())
}

#[test]
fn different_body_cannot_retain_the_captured_hash() -> Result<(), String> {
    let fixture = fixture()?;
    let changed = TEXT.replace("work", "evil");
    let changed_hash = sha256_hex(changed.as_bytes());
    assert_eq!(TEXT.len(), changed.len());
    for hash in [&fixture.hash, &changed_hash] {
        let result = materialize_captured_branch_catalog(
            fixture.root.clone(),
            &fixture.state,
            &[(PATH, hash, &changed)],
        );
        assert!(matches!(result, Err(error) if error.contains("SHA mismatch")));
    }
    Ok(())
}

#[test]
fn transient_working_tree_body_cannot_forge_branch_excerpts() -> Result<(), String> {
    let fixture = fixture()?;
    let sources = [(PATH, fixture.hash.as_str(), TEXT)];
    let expected =
        materialize_captured_branch_catalog(fixture.root.clone(), &fixture.state, &sources)?;
    std::fs::write(&fixture.path, TEXT.replace("work", "evil"))
        .map_err(|error| error.to_string())?;
    let during =
        materialize_captured_branch_catalog(fixture.root.clone(), &fixture.state, &sources);
    std::fs::write(&fixture.path, TEXT).map_err(|error| error.to_string())?;
    let during = during?;
    assert_eq!(
        serde_json::to_value(expected).map_err(|error| error.to_string())?,
        serde_json::to_value(during).map_err(|error| error.to_string())?,
    );
    let missing = materialize_captured_branch_catalog(fixture.root, &fixture.state, &[]);
    assert!(matches!(missing, Err(error) if error.contains("population differs")));
    Ok(())
}

#[test]
fn duplicate_captured_source_is_rejected() -> Result<(), String> {
    let fixture = fixture()?;
    let source = (PATH, fixture.hash.as_str(), TEXT);
    let result =
        materialize_captured_branch_catalog(fixture.root, &fixture.state, &[source, source]);
    assert!(matches!(result, Err(error) if error.contains("duplicate captured")));
    Ok(())
}
