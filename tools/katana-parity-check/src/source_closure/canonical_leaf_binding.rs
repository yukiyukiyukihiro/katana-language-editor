use super::requirement_reference_catalog::semantic_membership::canonical as semantic;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use super::artifact_model::SourceClosureArtifact;
use super::artifact_model::{BranchCatalogArtifact, LeafStatusRecord};
use super::requirement_binding::RequirementBindingResult;
use super::requirement_source_inventory::RequirementSourceInventoryReport;
use super::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod construction;
#[path = "canonical_leaf_binding/support.rs"]
mod support;
#[path = "canonical_leaf_binding/validation.rs"]
mod validation;

pub(crate) const SOURCE_ANALYSIS_REVISION: &str = "kle.source-analysis.v9";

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

    pub(crate) fn release_completeness_errors(&self) -> Vec<String> {
        let mut errors = self.source_completeness_errors();
        errors.extend(semantic::completeness_errors(&self.semantic_memberships));
        errors
    }

    pub(super) fn source_completeness_errors(&self) -> Vec<String> {
        let mut errors = Vec::new();
        self.append_capture_completeness_errors(&mut errors);
        self.append_binding_completeness_errors(&mut errors);
        self.append_structured_completeness_errors(&mut errors);
        errors
    }

    fn append_capture_completeness_errors(&self, errors: &mut Vec<String>) {
        if !self.branch_scopes.is_captured() {
            errors.push("canonical binding branch scopes were not captured".into());
        }
        if matches!(
            self.source_anchors,
            super::source_anchor_binding::SourceAnchorEvidence::NotCaptured { .. }
        ) {
            errors.push("canonical binding source anchors were not captured".into());
        }
        if self
            .inventory
            .rows
            .iter()
            .any(|row| !row.unresolved.is_empty())
        {
            errors.push("canonical binding has unresolved inventory rows".into());
        }
    }

    fn append_binding_completeness_errors(&self, errors: &mut Vec<String>) {
        if !self.t2.unresolved.is_empty() || !self.t2.unbound_branches.is_empty() {
            errors.push("canonical binding has unresolved or unbound T2 population".into());
        }
        if !self.t3.unresolved.is_empty() || !self.t3.unmatched_requirement_binding_ids.is_empty() {
            errors.push("canonical binding has unresolved or unmatched T3 population".into());
        }
    }

    fn append_structured_completeness_errors(&self, errors: &mut Vec<String>) {
        if !self.structured.unmatched_requirement_binding_ids.is_empty()
            || !self.structured.zero_reference_routes.is_empty()
            || !self.structured.requirement_unresolved.is_empty()
            || !self.structured.unbound_branches.is_empty()
            || !self.structured.source_action_unresolved.is_empty()
        {
            errors.push("canonical binding has unresolved structured candidate population".into());
        }
    }
}

#[cfg(test)]
#[path = "canonical_source_revision_tests.rs"]
mod tests;
