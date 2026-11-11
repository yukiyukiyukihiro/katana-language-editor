use std::collections::BTreeMap;
use std::path::Path;

use crate::source_closure::{
    artifact_model::BranchRecord,
    ast_scan::SourceClosureVisitor,
    branch_catalog::scope_evidence::model::ScopedBranch,
    branch_catalog::{cfg_scope::CfgScopeIndex, record},
    profile_model::ProfileRecord,
    scan_state::{ControlFlowKind, ScanState},
};

pub(super) type FixtureSources<'a> = BTreeMap<&'a str, (&'a str, CfgScopeIndex)>;

pub(super) fn scan_fixture_sources<'a>(
    root_path: &Path,
    files: &'a [(&'a str, &'a str)],
) -> Result<(ScanState, FixtureSources<'a>), String> {
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    let mut sources = BTreeMap::new();
    for (path, text) in files {
        let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
        SourceClosureVisitor::new(
            root_path,
            &root_path.join(path),
            path,
            &mut state,
            &mut discovered,
        )
        .scan_file(&syntax);
        sources.insert(*path, (*text, CfgScopeIndex::parse(text)?));
    }
    Ok((state, sources))
}

type FixtureBranches = (Vec<BranchRecord>, Vec<ScopedBranch>);

pub(super) fn fixture_branches(
    state: &ScanState,
    profiles: &[ProfileRecord],
    sources: &FixtureSources<'_>,
) -> Result<FixtureBranches, String> {
    let mut records = Vec::new();
    let mut captured = Vec::new();
    for edge in &state.edges {
        if ControlFlowKind::parse(&edge.kind).is_none() {
            continue;
        }
        let (text, scopes) = sources
            .get(edge.from_file.as_str())
            .ok_or("fixture edge source absent")?;
        let branch = record::from_edge(edge, profiles, text, scopes)?;
        captured.push(ScopedBranch {
            branch_id: branch.branch_id.clone(),
            edge: edge.clone(),
        });
        records.push(branch);
    }
    records.sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    captured.sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    Ok((records, captured))
}
