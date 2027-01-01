use std::path::PathBuf;

use super::super::materialize_branch_catalog_with_reader as from_reader;
use super::materialize_captured_branch_catalog;
use super::materialize_captured_branch_catalog as empty;
use super::materialize_captured_branch_catalog_with_profiles as with_profiles;
use crate::{
    capability_manifest::capability_manifest_test_fixtures::{FixtureBuilder, FixtureDirectory},
    source_closure::{
        ast_scan::SourceClosureVisitor,
        fingerprint::sha256_hex,
        model::{BranchCatalogArtifact, ManifestRoot, ProfileRecord},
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

/* WHY: syntactic IDの伝播だけを検査し、runner認証やOS実行の証拠にはしない。 */
fn profile(id: &str) -> ProfileRecord {
    ProfileRecord {
        id: id.into(),
        runner_label: "syntactic-only".into(),
        katana_revision: "unit-test-only".into(),
        fingerprint: "unit-only".into(),
        rustc_host_triple: "syntactic-only".into(),
        rustc_cfg_sha256: "unit-only".into(),
        cargo_resolution_sha256: "unit-only".into(),
        lockfile_sha256: "unit-only".into(),
        active_edge_ids: Vec::new(),
        inactive_cfg_edges: Vec::new(),
    }
}

fn bytes(catalog: &BranchCatalogArtifact) -> Result<Vec<u8>, String> {
    serde_json::to_vec(catalog).map_err(|error| error.to_string())
}

#[test]
fn explicit_profiles_match_full_shared_reader_records() -> Result<(), String> {
    let f = fixture()?;
    let profiles = [profile("syntactic-a"), profile("syntactic-b")];
    let sources = [(PATH, f.hash.as_str(), TEXT)];
    let expected = from_reader(f.root.clone(), &f.state, &profiles, |_| Ok(TEXT.into()))?;
    let actual = with_profiles(f.root, &f.state, &profiles, &sources)?;
    assert!(!actual.branches.is_empty());
    assert_eq!(bytes(&actual)?, bytes(&expected)?);
    for branch in &actual.branches {
        assert_eq!(branch.active_profile_ids, ["syntactic-a", "syntactic-b"]);
    }
    assert!(!f.path.exists());
    Ok(())
}

#[test]
fn explicit_profile_mutation_and_empty_compatibility_never_invent_profiles() -> Result<(), String> {
    let f = fixture()?;
    let sources = [(PATH, f.hash.as_str(), TEXT)];
    let mut profiles = [profile("syntactic-only")];
    let mut expected = with_profiles(f.root.clone(), &f.state, &profiles, &sources)?;
    assert!(!expected.branches.is_empty());
    for branch in &expected.branches {
        assert_eq!(branch.active_profile_ids, ["syntactic-only"]);
    }
    assert_ne!(profiles[0].id, "changed-syntactic-only");
    profiles[0].id = "changed-syntactic-only".into();
    let actual = with_profiles(f.root.clone(), &f.state, &profiles, &sources)?;
    assert_ne!(bytes(&actual)?, bytes(&expected)?);
    for branch in &mut expected.branches {
        branch.active_profile_ids = vec![profiles[0].id.clone()];
    }
    assert_eq!(bytes(&actual)?, bytes(&expected)?);
    let legacy = empty(f.root.clone(), &f.state, &sources)?;
    let explicit_empty = with_profiles(f.root, &f.state, &[], &sources)?;
    assert_eq!(legacy.branches.len(), expected.branches.len());
    for branch in &legacy.branches {
        assert!(branch.active_profile_ids.is_empty());
    }
    assert_eq!(bytes(&legacy)?, bytes(&explicit_empty)?);
    Ok(())
}
