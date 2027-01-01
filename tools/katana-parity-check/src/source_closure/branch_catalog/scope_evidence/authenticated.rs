use super::model::ScopeCatalog;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::scope_evidence::validation,
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
};

pub(super) fn validate(
    catalog: &ScopeCatalog,
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
    sdk: &SdkSourceRoot,
) -> Result<(), String> {
    for file in &catalog.files {
        let raw = sdk.read(&file.path)?;
        let closure = source
            .files
            .iter()
            .find(|candidate| candidate.path == file.path)
            .ok_or_else(|| {
                format!(
                    "branch scope file absent from canonical source: {}",
                    file.path
                )
            })?;
        if raw != file.source_utf8.as_bytes()
            || sha256_hex(&raw) != file.sha256
            || file.sha256 != closure.sha256
        {
            return Err(format!(
                "SDK-authenticated source differs from branch scope or closure: {}",
                file.path
            ));
        }
    }
    validation::validate(catalog, source, source_bytes, branches)
}
