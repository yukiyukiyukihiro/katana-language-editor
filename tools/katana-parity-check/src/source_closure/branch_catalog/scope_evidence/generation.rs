use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::model::{SCHEMA, ScopeCatalog, ScopeFile, ScopedBranch};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
    scan_state::ScanState,
};

pub(super) fn capture(
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
    state: &ScanState,
    katana_root: &Path,
) -> Result<ScopeCatalog, String> {
    let sdk = SdkSourceRoot::open(katana_root)?;
    let files = capture_files(source, &sdk)?;
    let scoped_branches = capture_branches(branches, state)?;
    Ok(ScopeCatalog {
        schema: SCHEMA.into(),
        source_closure_sha256: sha256_hex(source_bytes),
        root: source.root.clone(),
        files,
        branches: scoped_branches,
    })
}

fn capture_files(
    source: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
) -> Result<Vec<ScopeFile>, String> {
    let mut files = Vec::new();
    for path in source
        .files
        .iter()
        .map(|file| &file.path)
        .collect::<BTreeSet<_>>()
    {
        crate::source_closure::operational_evidence::validate_rust_source_path(path)?;
        let bytes = sdk.read(path)?;
        let sha256 = sha256_hex(&bytes);
        if sha256 != super::validation::canonical_file_hash(source, path)? {
            return Err(format!(
                "branch scope Git source differs from canonical file: {path}"
            ));
        }
        files.push(ScopeFile {
            path: path.clone(),
            sha256,
            source_utf8: String::from_utf8(bytes)
                .map_err(|error| format!("branch scope source is not UTF-8: {path}: {error}"))?,
        });
    }
    Ok(files)
}

fn capture_branches(
    branches: &BranchCatalogArtifact,
    state: &ScanState,
) -> Result<Vec<ScopedBranch>, String> {
    let edges = state
        .edges
        .iter()
        .map(|edge| (&edge.id, edge))
        .collect::<BTreeMap<_, _>>();
    if edges.len() != state.edges.len() {
        return Err("branch scope capture has duplicate edge IDs".into());
    }
    let mut scoped_branches = Vec::new();
    for branch in &branches.branches {
        let [edge_id] = branch.incoming_edges.as_slice() else {
            return Err(format!(
                "branch scope {} requires exactly one source edge",
                branch.branch_id
            ));
        };
        let edge = edges
            .get(edge_id)
            .ok_or_else(|| format!("branch scope source edge missing: {edge_id}"))?;
        scoped_branches.push(ScopedBranch {
            branch_id: branch.branch_id.clone(),
            edge: (**edge).clone(),
        });
    }
    scoped_branches.sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    Ok(scoped_branches)
}
