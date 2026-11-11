use std::collections::{BTreeMap, BTreeSet};

use super::{ValidatedSources, canonical_file_hash};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    branch_catalog::{cfg_scope::CfgScopeIndex, scope_evidence::model::ScopeCatalog},
    fingerprint::sha256_hex,
};

pub(super) fn reconstruct<'a>(
    catalog: &'a ScopeCatalog,
    source: &SourceClosureArtifact,
) -> Result<ValidatedSources<'a>, String> {
    let expected_paths = source
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<BTreeSet<_>>();
    let paths = catalog
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    if paths != expected_paths.iter().copied().collect::<Vec<_>>() {
        return Err("branch scope catalog has added/missing/reordered file records".into());
    }
    let mut sources = BTreeMap::new();
    for file in &catalog.files {
        sources.insert(file.path.as_str(), reconstruct_source(file, source)?);
    }
    Ok(sources)
}

fn reconstruct_source<'a>(
    file: &'a super::super::model::ScopeFile,
    source: &SourceClosureArtifact,
) -> Result<(&'a str, CfgScopeIndex), String> {
    crate::source_closure::operational_evidence::validate_rust_source_path(&file.path)?;
    if file.sha256 != sha256_hex(file.source_utf8.as_bytes())
        || file.sha256 != canonical_file_hash(source, &file.path)?
    {
        return Err(format!(
            "branch scope embedded source hash mismatch: {}",
            file.path
        ));
    }
    Ok((
        file.source_utf8.as_str(),
        CfgScopeIndex::parse(&file.source_utf8)?,
    ))
}
