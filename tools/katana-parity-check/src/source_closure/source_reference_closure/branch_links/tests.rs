#![cfg(test)]

mod assertions;
mod baselines;
mod boundaries;
mod bytes;
mod claims;
mod dialog;
mod dispatch;
mod fixture;
mod guards;
mod handlers;
mod inspection;
mod oracle;
mod parents;
mod support;
mod temporary;

#[test]
fn genuine_file_open_chain_and_same_file_test_support_remain_distinct() -> Result<(), String> {
    fixture::with_positive(baselines::distinct)
}

#[test]
fn full_raw_populations_bytes_reasons_and_order_are_unchanged() -> Result<(), String> {
    fixture::with_positive(baselines::raw)
}

#[test]
fn genuine_relations_bind_final_source_branch_and_canonical_bytes() -> Result<(), String> {
    fixture::with_positive(bytes::final_bytes)
}

#[test]
fn foreign_or_shifted_branch_site_cannot_inherit_execution_relation() -> Result<(), String> {
    fixture::with_positive(claims::metadata)
}

#[test]
fn test_source_support_cannot_cover_production_helper_or_another_test() -> Result<(), String> {
    fixture::with_positive(claims::support_target)
}

#[test]
fn support_marker_without_exact_test_or_canonical_owner_is_rejected() -> Result<(), String> {
    fixture::with_positive(support::markers)
}

#[test]
fn full_occurrence_and_ordered_candidate_identity_are_required() -> Result<(), String> {
    fixture::with_positive(claims::occurrence)
}

#[test]
fn missing_duplicate_and_reordered_relation_records_are_rejected() -> Result<(), String> {
    fixture::with_positive(claims::population)
}

#[test]
fn missing_or_changed_call_continuation_cannot_become_support() -> Result<(), String> {
    fixture::with_positive(parents::calls)
}

#[test]
fn runtime_helper_and_unknown_source_edges_stay_open() -> Result<(), String> {
    fixture::with_positive(baselines::unknown)
}

#[test]
fn existing_collapse_relation_and_no_action_outcome_are_not_support_fallbacks() -> Result<(), String>
{
    fixture::with_positive(boundaries::collapse)
}

#[test]
fn omitted_ast_site_or_source_file_cannot_shrink_the_obligation_universe() -> Result<(), String> {
    fixture::with_positive(parents::omissions)
}

#[test]
fn raw_unbound_and_structured_copies_cannot_diverge() -> Result<(), String> {
    fixture::with_positive(parents::raw_copies)
}

#[test]
fn all_unbound_support_and_execution_claims_are_rejected() -> Result<(), String> {
    fixture::with_positive(boundaries::all_support)
}

#[test]
fn genuine_source_proof_does_not_close_execution_or_historical_residuals() -> Result<(), String> {
    fixture::with_positive(baselines::residuals)
}

#[test]
fn original_tab_partition_survives_new_reviewed_mapping_fragments() -> Result<(), String> {
    fixture::with_positive(boundaries::partition)
}
