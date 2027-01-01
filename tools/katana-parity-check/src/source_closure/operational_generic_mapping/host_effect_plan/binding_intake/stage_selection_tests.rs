use std::collections::BTreeMap;

use super::super::super::super::{HostEffectStages, stage_selector::selection_json};
use super::*;

fn canonical(mut stage: HostEffectStage) -> HostEffectStage {
    stage.leaf_id = format!("source-candidate:{}", stage.source_candidate_fingerprint);
    stage
}

fn position() -> HostEffectStage {
    let mut stage = stage(
        POSITION_CANDIDATE,
        POSITION_BRANCH,
        POSITION_SPAN,
        POSITION_CONSTRUCTION,
    );
    stage.requirement_binding.source_excerpt_sha256 = POSITION_EXCERPT.into();
    stage
}

#[test]
fn selects_only_the_requested_reviewed_route() -> Result<(), String> {
    const LEAF_FIELD: &str = "expected_leaf_id";
    const CANDIDATE_FIELD: &str = "expected_source_candidate_fingerprint";
    let stages = HostEffectStages {
        in_process_host: vec![
            canonical(ungroup()),
            canonical(transfer()),
            canonical(position()),
        ],
        ..Default::default()
    };
    for (case, candidate) in [
        (ReorderRoute::Transfer, TRANSFER_CANDIDATE),
        (ReorderRoute::Ungroup, UNGROUP_CANDIDATE),
        (ReorderRoute::Position, POSITION_CANDIDATE),
    ] {
        let identity = selection_json(&stages, case)?;
        let fields: BTreeMap<String, String> =
            serde_json::from_str(&identity).map_err(|error| error.to_string())?;
        let leaf = format!("source-candidate:{candidate}");
        let expected = BTreeMap::from([
            (LEAF_FIELD.to_owned(), leaf),
            (CANDIDATE_FIELD.to_owned(), candidate.to_owned()),
        ]);
        assert_eq!(fields, expected);
    }
    Ok(())
}

#[test]
fn position_stage_rejects_same_slot_media_and_mismatched_source() -> Result<(), String> {
    let stage = position();
    let expected = bytes(&binding(&stage, POSITION_CASE))?;
    validate(&stage, &expected)?;
    for old in [TRANSFER_CASE, UNGROUP_CASE] {
        assert!(validate(&stage, &bytes(&binding(&stage, old))?).is_err());
    }
    assert!(validate(&ungroup(), &expected).is_err());
    let mut wrong_excerpt = position();
    wrong_excerpt.requirement_binding.source_excerpt_sha256 = CATALOG_EXCERPT.into();
    assert!(validate(&wrong_excerpt, &expected).is_err());
    let mut wrong_action = position();
    wrong_action.source_action_route.construction.span = UNGROUP_CONSTRUCTION.into();
    assert!(validate(&wrong_action, &expected).is_err());
    Ok(())
}

#[test]
fn rejects_missing_native_only_duplicate_and_noncanonical_stages() {
    const CASE: ReorderRoute = ReorderRoute::Transfer;
    let mut stages = HostEffectStages {
        in_process_host: vec![canonical(ungroup())],
        ..Default::default()
    };
    assert!(selection_json(&stages, CASE).is_err());
    /* WHY: ルートが一致しても native 区画を選択対象にしない。 */
    stages.native_external_host.push(canonical(transfer()));
    assert!(selection_json(&stages, CASE).is_err());
    stages.in_process_host.push(transfer());
    assert!(selection_json(&stages, CASE).is_err());
    stages.in_process_host = vec![canonical(transfer()), canonical(transfer())];
    assert!(selection_json(&stages, CASE).is_err());
}

#[test]
fn rejects_nearby_reorder_stages_without_functional_evidence() {
    const OTHER_ACTION: &str = "OtherAction";
    const OTHER_PATH: &str = "different.rs";
    let mut stage = canonical(transfer());
    stage.source_branch_ids = vec![UNGROUP_BRANCH.into()];
    assert!(classify(&stage).is_none());
    let mut stage = canonical(transfer());
    stage.source_action_route.action_variant = OTHER_ACTION.into();
    assert!(classify(&stage).is_none());
    let mut stage = canonical(transfer());
    stage.requirement_binding.source_path = OTHER_PATH.into();
    assert!(classify(&stage).is_none());
    let mut stage = canonical(transfer());
    stage.requirement_binding.source_sha256 = CATALOG_EXCERPT.into();
    assert!(classify(&stage).is_none());
    let mut stage = canonical(ungroup());
    stage.source_action_route.construction.span = TRANSFER_CONSTRUCTION.into();
    assert!(classify(&stage).is_none());
}
