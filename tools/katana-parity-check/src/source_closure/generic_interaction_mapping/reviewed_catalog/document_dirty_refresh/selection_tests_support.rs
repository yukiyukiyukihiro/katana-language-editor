use super::*;

pub(super) fn actual_sdk_t2_t3_selects_exactly_two_of_fourteen_update_buffer_candidates()
-> Result<(), String> {
    let inputs = fixture::load()?;
    let candidates = &inputs.source_leaf_candidates.candidates;
    let before = serde_json::to_vec(candidates).map_err(|error| error.to_string())?;
    let selected = select(
        candidates,
        &inputs.branch_catalog,
        &inputs.action_origins,
        &inputs.sources(),
        inputs.core.as_bytes(),
    )?;
    fixture::assert_population(candidates)?;
    assert_eq!(selected.len(), 2);
    for (selection, pin) in selected.iter().zip(pins::OUTCOMES) {
        assert_eq!(selection.candidate.identity_fingerprint, pin.fingerprint);
        assert_eq!(
            selection.candidate.requirement_binding.branch_id,
            pin.branch_id
        );
    }
    assert_eq!(
        serde_json::to_vec(candidates).map_err(|e| e.to_string())?,
        before
    );
    assert_parent_selection(inputs)?;
    inputs.assert_partition_unchanged()
}

fn assert_parent_selection(inputs: &fixture::Inputs) -> Result<(), String> {
    let selected = parent::select(
        &inputs.all_requirement_bindings,
        &inputs.source_action_bindings,
        &inputs.source_leaf_candidates,
        &inputs.branch_catalog,
    )?;
    assert_eq!(selected.len(), pins::OUTCOMES.len());
    for item in selected {
        let derived =
            crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate::derive(
                item.candidate.requirement_binding.clone(),
                item.candidate.route.clone(),
            )?;
        assert_eq!(
            item.candidate.requirement_binding,
            derived.requirement_binding
        );
        assert_eq!(
            serde_json::to_vec(&item.candidate.route).map_err(|e| e.to_string())?,
            serde_json::to_vec(&derived.route).map_err(|e| e.to_string())?
        );
        assert_eq!(
            item.candidate.identity_fingerprint,
            derived.identity_fingerprint
        );
    }
    tamper::reject_parent_binding_order(inputs)?;
    Ok(())
}

pub(super) fn actual_sdk_outcomes_keep_distinct_guards_and_do_not_claim_render_or_search_open()
-> Result<(), String> {
    let inputs = fixture::load()?;
    let selected = select(
        &inputs.source_leaf_candidates.candidates,
        &inputs.branch_catalog,
        &inputs.action_origins,
        &inputs.sources(),
        inputs.core.as_bytes(),
    )?;
    outcomes::assert_source_outcomes(inputs, &selected)?;
    let (preview, preview_effect) = projection::presentation(&selected[0]);
    let (search, search_effect) = projection::presentation(&selected[1]);
    assert_eq!(
        preview[1],
        "The active document content changed its revision and its path is not HTML"
    );
    assert_eq!(
        search[1],
        "The active document content changed its revision and document search is open"
    );
    assert!(
        preview_effect.contains("requests full_refresh_preview with resolved diagram concurrency")
    );
    assert!(preview_effect.contains("neither completed preview rendering nor a disk write"));
    assert!(search_effect.contains("refreshes document search matches with the changed content"));
    assert!(search_effect.contains("neither opening search nor an IME commit"));
    assert!(search_effect.contains("no disk write or observed disk invariance"));
    assert!(!preview_effect.contains("refreshes document search matches"));
    assert!(!search_effect.contains("requests full_refresh_preview"));
    Ok(())
}
