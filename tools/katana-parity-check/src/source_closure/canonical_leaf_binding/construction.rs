use super::{CanonicalLeafBindingEvidence, SOURCE_ANALYSIS_REVISION, support::inventory};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::BranchScopeEvidence,
    requirement_binding::RequirementBindingResult,
    scan_state::ScanState,
    source_action_binding::SourceActionBindingReport,
    source_anchor_binding::SourceAnchorEvidence,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

impl CanonicalLeafBindingEvidence {
    pub(in crate::source_closure) fn build_with_evidence(
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        state: &ScanState,
        source_anchors: SourceAnchorEvidence,
        branch_scopes: BranchScopeEvidence,
        semantic_memberships: super::semantic::CanonicalMembershipEvidence,
    ) -> Result<Self, String> {
        let inventory = inventory(source)?;
        let t2 = RequirementBindingResult::build(&inventory.entries(), source, branches)?;
        let t3 = SourceActionBindingReport::build(state, source, &t2)?;
        let structured = StructuredLeafCandidatesReport::build(source, branches, &t2, &t3)?;
        Ok(Self {
            source_analysis_revision: SOURCE_ANALYSIS_REVISION.into(),
            inventory,
            t2,
            t3,
            structured,
            source_anchors,
            branch_scopes,
            semantic_memberships,
        })
    }

    #[cfg(test)]
    pub(crate) fn build(
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        state: &ScanState,
    ) -> Result<Self, String> {
        Self::build_with_source_anchors(
            source,
            branches,
            state,
            SourceAnchorEvidence::NotCaptured {
                reason: "unit fixture has no fixed-source capture".into(),
            },
        )
    }

    #[cfg(test)]
    pub(crate) fn build_with_source_anchors(
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        state: &ScanState,
        source_anchors: SourceAnchorEvidence,
    ) -> Result<Self, String> {
        Self::build_with_evidence(
            source,
            branches,
            state,
            source_anchors,
            BranchScopeEvidence::NotCaptured {
                reason: "unit fixture has no branch-scope capture".into(),
            },
            super::semantic::CanonicalMembershipEvidence::NotCaptured {
                reason: "unit fixture has no semantic capture".into(),
            },
        )
    }
}
