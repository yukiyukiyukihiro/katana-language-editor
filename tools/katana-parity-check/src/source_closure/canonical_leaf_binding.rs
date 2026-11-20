use super::requirement_reference_catalog::semantic_membership::canonical as semantic;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use super::artifact_model::SourceClosureArtifact;
use super::artifact_model::{BranchCatalogArtifact, LeafStatusRecord};
use super::requirement_binding::RequirementBindingResult;
use super::requirement_source_inventory::RequirementSourceInventoryReport;
use super::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod completeness;
mod construction;
mod reference_context;
mod reference_validation;
mod sdk_validation;
#[path = "canonical_leaf_binding/support.rs"]
mod support;
#[path = "canonical_leaf_binding/validation.rs"]
mod validation;

pub(crate) const SOURCE_ANALYSIS_REVISION: &str = "kle.source-analysis.v11-file-command-family";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CanonicalLeafBindingEvidence {
    pub(crate) source_analysis_revision: String,
    pub(crate) inventory: RequirementSourceInventoryReport,
    pub(crate) t2: RequirementBindingResult,
    pub(crate) t3: super::source_action_binding::SourceActionBindingReport,
    pub(crate) structured: StructuredLeafCandidatesReport,
    pub(crate) source_anchors: super::source_anchor_binding::SourceAnchorEvidence,
    pub(crate) branch_scopes: super::branch_catalog::BranchScopeEvidence,
    pub(in crate::source_closure) semantic_memberships: semantic::CanonicalMembershipEvidence,
    pub(in crate::source_closure) reference_closure:
        super::source_reference_closure::ReferenceClosureCapture,
}

impl CanonicalLeafBindingEvidence {
    pub(crate) fn project_leafs(
        &self,
        branches: &BranchCatalogArtifact,
    ) -> Result<Vec<LeafStatusRecord>, String> {
        super::canonical_leaf_projection::project(self, branches)
    }

    pub(crate) fn enrich_leafs(
        &self,
        branches: &BranchCatalogArtifact,
        mapping: &super::generic_interaction_mapping::GenericInteractionMapping,
    ) -> Result<Vec<LeafStatusRecord>, String> {
        mapping.enrich(self, branches)
    }

    pub(crate) fn annotation_catalog(
        &self,
        branches: &BranchCatalogArtifact,
    ) -> Result<
        super::generic_interaction_annotation_catalog::GenericInteractionAnnotationCatalog,
        String,
    > {
        super::generic_interaction_annotation_catalog::GenericInteractionAnnotationCatalog::build(
            self, branches,
        )
    }

    pub(crate) fn validate_projection(
        &self,
        branches: &BranchCatalogArtifact,
        leafs: &[LeafStatusRecord],
    ) -> Result<(), String> {
        super::canonical_leaf_projection::validate(self, branches, leafs)
    }
}

#[cfg(test)]
#[path = "canonical_source_revision_tests.rs"]
mod tests;
