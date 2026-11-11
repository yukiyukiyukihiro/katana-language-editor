use serde::Serialize;

use crate::source_closure::{
    artifact_model::{BranchRecord, SourceClosureArtifact},
    requirement_reference_catalog::semantic_membership::canonical::{
        RetainedActionDiagnosticLink, ValidationContext,
    },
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
    same_route_scope_nesting: Vec<nesting::CandidateNesting>,
    retained_action_diagnostic_links: Vec<RetainedActionDiagnosticLink>,
}

impl SourceCandidateInspection {
    pub(super) fn new(
        source_candidates: StructuredLeafCandidatesReport,
        branches: &[BranchRecord],
        source: &SourceClosureArtifact,
        context: &ValidationContext,
    ) -> Result<Self, String> {
        let same_route_scope_nesting = nesting::collect(&source_candidates.candidates, branches)?;
        let retained_action_diagnostic_links = context.retained_action_diagnostic_links(
            source,
            &source_candidates.source_action_unresolved,
        )?;
        Ok(Self {
            schema: "kle.source-candidate-inspection.v3",
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            source_candidates,
            same_route_scope_nesting,
            retained_action_diagnostic_links,
        })
    }
}
