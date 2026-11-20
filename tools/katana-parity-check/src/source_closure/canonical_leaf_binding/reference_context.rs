use super::CanonicalLeafBindingEvidence;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    source_reference_closure::SourceParents,
};

impl CanonicalLeafBindingEvidence {
    pub(super) fn with_reference_parents<T>(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        bytes: &[u8],
        check: impl FnOnce(&SourceParents<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let scope_view = self.branch_scopes.validated_view(source, bytes, branches)?;
        let sources = scope_view.source_bytes();
        check(&SourceParents {
            source,
            source_bytes: bytes,
            branches,
            scopes: &self.branch_scopes,
            scope_view: &scope_view,
            inventory: &self.inventory,
            t2: &self.t2,
            t3: &self.t3,
            structured: &self.structured,
            semantic: &self.semantic_memberships,
            sources: &sources,
        })
    }
}
