use std::collections::BTreeMap;

use super::model::ScopeCatalog;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::cfg_scope::CfgScopeIndex,
};

mod authority;
mod branches;
mod files;

type ValidatedSources<'a> = BTreeMap<&'a str, (&'a str, CfgScopeIndex)>;

pub(super) fn canonical_file_hash<'a>(
    source: &'a SourceClosureArtifact,
    path: &str,
) -> Result<&'a str, String> {
    let mut matches = source.files.iter().filter(|file| file.path == path);
    let file = matches
        .next()
        .ok_or_else(|| format!("branch scope file absent from canonical source: {path}"))?;
    if matches.next().is_some() {
        return Err(format!("branch scope canonical file duplicated: {path}"));
    }
    Ok(&file.sha256)
}

pub(super) fn validate(
    catalog: &ScopeCatalog,
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
) -> Result<(), String> {
    authority::validate(catalog, source, source_bytes, branches)?;
    let sources = files::reconstruct(catalog, source)?;
    branches::validate(catalog, source, branches, &sources)
}
