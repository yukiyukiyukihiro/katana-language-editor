mod captured;
mod cfg_scope;
mod macro_recovery;
pub(super) use captured::materialize_captured_branch_catalog;
#[cfg(test)]
pub(super) use captured::materialize_captured_branch_catalog_with_profiles;
mod scope_evidence;
pub(in crate::source_closure) use scope_evidence::ValidatedScopeView;
pub(crate) use scope_evidence::{BranchScopeEvidence, ValidatedScopeSourceBytes};
#[path = "branch_catalog/record.rs"]
mod record;
#[path = "branch_catalog/source.rs"]
mod source;
mod syntax_sites;

#[cfg(test)]
mod tab_group_source_sites_tests;

use super::actual_reference::ActualReferenceBinding;
use super::model::{BranchCatalogArtifact, ManifestRoot, ProfileRecord};
use super::scan_state::{ControlFlowKind, ScanState};

pub(super) fn is_branch_kind(kind: &str) -> bool {
    ControlFlowKind::parse(kind).is_some()
}

#[cfg(test)]
pub(super) fn materialize_branch_catalog(
    root: ManifestRoot,
    state: &ScanState,
    profiles: &[ProfileRecord],
    katana_root: &std::path::Path,
) -> Result<BranchCatalogArtifact, String> {
    let source_root = katana_root.to_path_buf();
    materialize_branch_catalog_with_reader(root, state, profiles, |path| {
        std::fs::read_to_string(source_root.join(path))
            .map_err(|error| format!("failed to read branch source {}: {error}", path.display()))
    })
}

pub(super) fn materialize_authenticated_branch_catalog(
    root: ManifestRoot,
    state: &ScanState,
    profiles: &[ProfileRecord],
    binding: &ActualReferenceBinding<'_>,
) -> Result<BranchCatalogArtifact, String> {
    materialize_branch_catalog_with_reader(root, state, profiles, |path| {
        let bytes = binding.read_source(&binding.katana_root().join(path))?;
        String::from_utf8(bytes).map_err(|error| {
            format!(
                "branch source {} is not valid UTF-8: {error}",
                path.display()
            )
        })
    })
}

fn materialize_branch_catalog_with_reader(
    root: ManifestRoot,
    state: &ScanState,
    profiles: &[ProfileRecord],
    mut read_source: impl FnMut(&std::path::Path) -> Result<String, String>,
) -> Result<BranchCatalogArtifact, String> {
    let sources = indexed_branch_sources(state, &mut read_source)?;
    let mut branches = state
        .edges
        .iter()
        .filter(|edge| is_branch_kind(&edge.kind))
        .map(|edge| {
            let (source, scopes) = sources
                .get(&edge.from_file)
                .ok_or_else(|| format!("branch source not indexed: {}", edge.from_file))?;
            record::from_edge(edge, profiles, source, scopes)
        })
        .collect::<Result<Vec<_>, _>>()?;

    branches.sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    let unclassified_branch_ids = branches
        .iter()
        .map(|branch| branch.branch_id.clone())
        .collect();
    Ok(BranchCatalogArtifact {
        root,
        branches,
        unclassified_branch_ids,
    })
}

type IndexedBranchSources = std::collections::BTreeMap<String, (String, cfg_scope::CfgScopeIndex)>;

fn indexed_branch_sources(
    state: &ScanState,
    read_source: &mut impl FnMut(&std::path::Path) -> Result<String, String>,
) -> Result<IndexedBranchSources, String> {
    let mut sources = std::collections::BTreeMap::new();
    for edge in state.edges.iter().filter(|edge| is_branch_kind(&edge.kind)) {
        if sources.contains_key(&edge.from_file) {
            continue;
        }
        let text = read_source(std::path::Path::new(edge.from_file.as_str()))?;
        let scopes = cfg_scope::CfgScopeIndex::parse(&text)?;
        sources.insert(edge.from_file.clone(), (text, scopes));
    }
    Ok(sources)
}
