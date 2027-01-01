use super::rehash;
const EXPECTED_SELECTION_CONDITION_COUNT: usize = 7;

pub(super) fn assert_population_order_invariant(
    root: &std::path::Path,
    requirements: &[u8],
    mut analysis: super::RequirementAnalysis,
    original: &serde_json::Value,
) -> Result<(), String> {
    analysis.source_action_bindings.candidates.reverse();
    analysis.source_leaf_candidates.candidates.reverse();
    rehash(&mut analysis)?;
    let reversed = draft(root, requirements, &analysis)?;
    for field in [
        "registration_identity",
        "source_route_identity",
        "selection",
    ] {
        assert_eq!(reversed[field], original[field]);
    }
    assert_eq!(
        reversed["parents"]["structured_identity_set_sha256"],
        original["parents"]["structured_identity_set_sha256"]
    );
    assert_eq!(
        reversed["population"]["raw_zero_reference_set_sha256"],
        original["population"]["raw_zero_reference_set_sha256"]
    );
    Ok(())
}

pub(super) fn draft(
    root: &std::path::Path,
    requirements: &[u8],
    analysis: &super::RequirementAnalysis,
) -> Result<serde_json::Value, String> {
    serde_json::to_value(analysis.file_save_source_draft(root, requirements)?)
        .map_err(|error| error.to_string())
}

pub(super) fn assert_wire(value: &serde_json::Value) -> Result<(), String> {
    assert_eq!(value["schema"], "kle.static-command-source-draft.v1");
    assert_eq!(value["use_only"], "diagnostic_only");
    assert_eq!(value["execution"], "not_executed");
    assert_eq!(value["profile_authentication"], "not_authenticated");
    assert_eq!(value["canonical_candidate"], "ineligible");
    let conditions = value["selection"]["winner"]["requires_all"]
        .as_array()
        .ok_or("winner must be conditional")?;
    assert_eq!(conditions.len(), EXPECTED_SELECTION_CONDITION_COUNT);
    assert!(
        conditions
            .iter()
            .any(|condition| condition == "pending_not_overwritten_before_take")
    );
    for key in ["profiles", "candidate_identity", "branch_id", "passing"] {
        assert!(value.get(key).is_none());
    }
    assert!(
        serde_json::from_value::<
            crate::source_closure::generic_interaction_mapping::GenericInteractionMapping,
        >(value.clone())
        .is_err()
    );
    Ok(())
}
