use serde::Serialize;

use crate::source_closure::{
    artifact_model::{BranchRecord, SourceClosureArtifact},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_reference_catalog::semantic_membership::canonical::{
        RetainedActionDiagnosticLink, ValidationContext,
    },
    source_reference_closure::{BranchInspection, ValidatedReferenceClosure},
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

mod nesting;

#[derive(Serialize)]
pub(in crate::source_closure) struct SourceCandidateInspection {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    source_candidates: StructuredLeafCandidatesReport,
    branch_relations: BranchInspection,
    same_route_scope_nesting: Vec<nesting::CandidateNesting>,
    retained_action_diagnostic_links: Vec<RetainedActionDiagnosticLink>,
}

impl SourceCandidateInspection {
    pub(super) fn new(
        binding: CanonicalLeafBindingEvidence,
        reference: &ValidatedReferenceClosure,
        branches: &[BranchRecord],
        source: &SourceClosureArtifact,
        context: &ValidationContext,
    ) -> Result<Self, String> {
        let branch_relations = reference.inspect_branches(&binding)?;
        let source_candidates = binding.structured;
        let same_route_scope_nesting = nesting::collect(&source_candidates.candidates, branches)?;
        let retained_action_diagnostic_links = context.retained_action_diagnostic_links(
            source,
            &source_candidates.source_action_unresolved,
        )?;
        Ok(Self {
            schema: "kle.source-candidate-inspection.v4",
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            source_candidates,
            branch_relations,
            same_route_scope_nesting,
            retained_action_diagnostic_links,
        })
    }
}
