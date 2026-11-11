use serde::Serialize;

use crate::source_closure::{
    artifact_model::BranchRecord, structured_leaf_candidates::StructuredLeafCandidatesReport,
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
}

impl SourceCandidateInspection {
    pub(super) fn new(
        source_candidates: StructuredLeafCandidatesReport,
        branches: &[BranchRecord],
    ) -> Result<Self, String> {
        let same_route_scope_nesting = nesting::collect(&source_candidates.candidates, branches)?;
        Ok(Self {
            schema: "kle.source-candidate-inspection.v2",
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            source_candidates,
            same_route_scope_nesting,
        })
    }
}
