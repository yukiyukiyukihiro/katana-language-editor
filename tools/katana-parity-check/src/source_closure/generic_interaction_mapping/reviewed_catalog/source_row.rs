use crate::source_closure::{
    requirement_binding::RequirementBinding, source_action_binding::SourceActionFact,
    structured_leaf_candidates::StructuredLeafCandidate,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct SourceRow {
    source_candidate_fingerprint: String,
    #[serde(flatten)]
    requirement_binding: RequirementBinding,
    action_variant: String,
    definition: SourceActionFact,
    construction: SourceActionFact,
    dispatch: SourceActionFact,
    dispatch_variant_pattern: SourceActionFact,
    branch_span_precision: String,
    mapping_reviewed: bool,
}

pub(super) fn row(candidate: &StructuredLeafCandidate, mapping_reviewed: bool) -> SourceRow {
    let route = &candidate.route;
    SourceRow {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        requirement_binding: candidate.requirement_binding.clone(),
        action_variant: route.action_variant.clone(),
        definition: route.definition.clone(),
        construction: route.construction.clone(),
        dispatch: route.dispatch.clone(),
        dispatch_variant_pattern: route.dispatch_variant_pattern.clone(),
        branch_span_precision: route.branch_span_precision.clone(),
        mapping_reviewed,
    }
}
