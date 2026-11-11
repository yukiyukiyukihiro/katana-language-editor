use serde::Serialize;

use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

#[derive(Serialize)]
pub(in crate::source_closure) struct SourceCandidateInspection {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    source_candidates: StructuredLeafCandidatesReport,
}

impl SourceCandidateInspection {
    pub(super) fn new(source_candidates: StructuredLeafCandidatesReport) -> Self {
        Self {
            schema: "kle.source-candidate-inspection.v1",
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            source_candidates,
        }
    }
}
