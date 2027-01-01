use super::super::Fixture;
use super::scan::FixtureSources;
use crate::source_closure::{
    ManifestRoot,
    artifact_model::{BranchCatalogArtifact, BranchRecord, SourceClosureArtifact},
    branch_catalog::scope_evidence::model::{SCHEMA, ScopeCatalog, ScopeFile, ScopedBranch},
    edge_model::SourceClosureFile,
    fingerprint::sha256_hex,
    profile_model::ProfileRecord,
    scan_state::ScanState,
};

pub(super) fn assemble_fixture(
    root: ManifestRoot,
    profiles: Vec<ProfileRecord>,
    sources: FixtureSources<'_>,
    records: Vec<BranchRecord>,
    captured: Vec<ScopedBranch>,
    state: ScanState,
) -> Result<(Fixture, ScanState), String> {
    let source = fixture_source_artifact(root.clone(), profiles, &sources);
    let bytes = source.publication_bytes()?;
    let branches = fixture_branch_artifact(root.clone(), records);
    let catalog = fixture_scope_catalog(root, &bytes, &sources, captured);
    Ok((
        Fixture {
            source,
            bytes,
            branches,
            catalog,
        },
        state,
    ))
}

fn fixture_source_artifact(
    root: ManifestRoot,
    profiles: Vec<ProfileRecord>,
    sources: &FixtureSources<'_>,
) -> SourceClosureArtifact {
    SourceClosureArtifact {
        root,
        profiles,
        files: sources
            .iter()
            .map(|(path, (text, _))| SourceClosureFile {
                path: (*path).into(),
                sha256: sha256_hex(text.as_bytes()),
                incoming_edges: Vec::new(),
                classification: "synthetic_canonical_authority".into(),
                classification_rationale: "unit fixture; not native/provenance evidence".into(),
            })
            .collect(),
        external_ui_semantic_dependencies: Vec::new(),
        unresolved_edges: Vec::new(),
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    }
}

fn fixture_branch_artifact(
    root: ManifestRoot,
    records: Vec<BranchRecord>,
) -> BranchCatalogArtifact {
    BranchCatalogArtifact {
        root,
        unclassified_branch_ids: records
            .iter()
            .map(|branch| branch.branch_id.clone())
            .collect(),
        branches: records,
    }
}

fn fixture_scope_catalog(
    root: ManifestRoot,
    bytes: &[u8],
    sources: &FixtureSources<'_>,
    captured: Vec<ScopedBranch>,
) -> ScopeCatalog {
    ScopeCatalog {
        schema: SCHEMA.into(),
        source_closure_sha256: sha256_hex(bytes),
        root,
        files: sources
            .iter()
            .map(|(path, (text, _))| ScopeFile {
                path: (*path).into(),
                sha256: sha256_hex(text.as_bytes()),
                source_utf8: (*text).into(),
            })
            .collect(),
        branches: captured,
    }
}
