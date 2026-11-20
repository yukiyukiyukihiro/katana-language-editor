use super::{BranchScopeEvidence, ValidatedScopeSourceBytes, model::ScopeCatalog};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    edge_model::ClosureEdge,
};

#[cfg(test)]
#[path = "view/tests.rs"]
mod tests;

pub(in crate::source_closure) struct ValidatedScopeView<'s, 'i> {
    catalog: &'s ScopeCatalog,
    source: &'i SourceClosureArtifact,
    bytes: &'i [u8],
    branches: &'i BranchCatalogArtifact,
}

pub(super) fn capture<'s, 'i>(
    evidence: &'s BranchScopeEvidence,
    source: &'i SourceClosureArtifact,
    bytes: &'i [u8],
    branches: &'i BranchCatalogArtifact,
) -> Result<ValidatedScopeView<'s, 'i>, String> {
    /* WHY: 旧source-byte入口と同じfresh検証一回で、同じimmutable入力だけを封じる。 */
    evidence.validate(source, bytes, branches)?;
    let BranchScopeEvidence::Captured { catalog } = evidence else {
        return Err("semantic capture requires validated branch-scope source bytes".into());
    };
    Ok(ValidatedScopeView {
        catalog,
        source,
        bytes,
        branches,
    })
}

impl<'s> ValidatedScopeView<'s, '_> {
    pub(in crate::source_closure) fn source_bytes(&self) -> Vec<ValidatedScopeSourceBytes<'s>> {
        self.catalog
            .files
            .iter()
            .map(|file| {
                (
                    file.path.as_str(),
                    file.sha256.as_str(),
                    file.source_utf8.as_str(),
                )
            })
            .collect()
    }

    pub(in crate::source_closure) fn branch_sites(
        &self,
    ) -> impl Iterator<Item = (&'s str, &'s ClosureEdge)> {
        self.catalog
            .branches
            .iter()
            .map(|row| (row.branch_id.as_str(), &row.edge))
    }

    pub(in crate::source_closure) fn require_inputs(
        &self,
        evidence: &BranchScopeEvidence,
        source: &SourceClosureArtifact,
        bytes: &[u8],
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        let BranchScopeEvidence::Captured { catalog } = evidence else {
            return Err("validated scope view requires captured evidence".into());
        };
        if !std::ptr::eq(self.catalog, catalog.as_ref())
            || !std::ptr::eq(self.source, source)
            || !std::ptr::eq(self.bytes, bytes)
            || !std::ptr::eq(self.branches, branches)
        {
            return Err("validated scope view belongs to different immutable inputs".into());
        }
        Ok(())
    }
}
