use super::{parent, pins, projection, select, source};

#[path = "fixture.rs"]
mod fixture;
#[path = "outcome_tests.rs"]
mod outcomes;
#[path = "selection_tests_support.rs"]
mod selection_tests_support;
#[path = "tamper_tests.rs"]
mod tamper;

#[test]
fn actual_sdk_t2_t3_selects_exactly_two_of_fourteen_update_buffer_candidates() -> Result<(), String>
{
    selection_tests_support::actual_sdk_t2_t3_selects_exactly_two_of_fourteen_update_buffer_candidates()
}

#[test]
fn actual_sdk_outcomes_keep_distinct_guards_and_do_not_claim_render_or_search_open()
-> Result<(), String> {
    selection_tests_support::actual_sdk_outcomes_keep_distinct_guards_and_do_not_claim_render_or_search_open()
}

#[test]
fn actual_sdk_missing_duplicate_or_wrong_requirement_candidates_are_rejected() -> Result<(), String>
{
    let inputs = fixture::load()?;
    for pin in pins::OUTCOMES {
        let mut candidates = inputs.source_leaf_candidates.candidates.clone();
        let index = tamper::index(&candidates, pin.fingerprint)?;
        let original = candidates.remove(index);
        tamper::reject_candidates(inputs, &candidates, "candidate is missing")?;
        candidates.insert(index, original.clone());
        candidates.push(original.clone());
        tamper::reject_candidates(inputs, &candidates, "duplicate candidate IDs")?;
        let _ = candidates.pop();
        candidates[index].requirement_binding.requirement_id = "text.editable".into();
        tamper::reject_candidates(
            inputs,
            &candidates,
            "requirement or handler identity differs",
        )?;
    }
    Ok(())
}

#[test]
fn actual_sdk_complete_definition_construction_dispatch_and_pattern_are_bound() -> Result<(), String>
{
    let inputs = fixture::load()?;
    for fact in ["definition", "construction", "dispatch", "pattern"] {
        for field in ["path", "sha256", "span"] {
            tamper::reject_route_fact(inputs, fact, field)?;
        }
    }
    tamper::reject_route_metadata(inputs)
}

#[test]
fn actual_sdk_swapped_outcome_binding_and_branch_excerpt_are_rejected() -> Result<(), String> {
    let inputs = fixture::load()?;
    let mut candidates = inputs.source_leaf_candidates.candidates.clone();
    let preview = tamper::index(&candidates, pins::OUTCOMES[0].fingerprint)?;
    let search = tamper::index(&candidates, pins::OUTCOMES[1].fingerprint)?;
    candidates[preview].requirement_binding = candidates[search].requirement_binding.clone();
    tamper::reject_candidates(
        inputs,
        &candidates,
        "requirement or handler identity differs",
    )?;
    let mut branches = inputs.branch_catalog.clone();
    let branch = branches
        .branches
        .iter_mut()
        .find(|b| b.branch_id == pins::OUTCOMES[0].branch_id)
        .ok_or("missing preview branch")?;
    branch.condition.push_str(" changed");
    let error = select(
        &inputs.source_leaf_candidates.candidates,
        &branches,
        &inputs.action_origins,
        &inputs.sources(),
        inputs.core.as_bytes(),
    )
    .err()
    .ok_or("branch tamper accepted")?;
    assert!(error.contains("handler branch source differs"), "{error}");
    Ok(())
}

#[test]
fn actual_sdk_closed_search_html_or_changed_revision_source_is_not_admitted() -> Result<(), String>
{
    let inputs = fixture::load()?;
    for &(path, line, original, changed) in tamper::GUARD_TAMPERS {
        tamper::reject_source(inputs, path, line, original, changed)?;
    }
    Ok(())
}

#[test]
fn actual_sdk_other_update_buffer_emitter_cannot_replace_dirty_refresh_candidate()
-> Result<(), String> {
    let inputs = fixture::load()?;
    let mut candidates = inputs.source_leaf_candidates.candidates.clone();
    let other = candidates
        .iter()
        .find(|c| {
            c.route.action_variant == "UpdateBuffer"
                && c.requirement_binding.requirement_id != pins::REQUIREMENT
        })
        .ok_or("missing other UpdateBuffer candidate")?
        .clone();
    let index = tamper::index(&candidates, pins::OUTCOMES[0].fingerprint)?;
    assert_eq!(
        other.route.construction.span,
        candidates[index].route.construction.span
    );
    candidates[index].requirement_binding = other.requirement_binding;
    tamper::reject_candidates(
        inputs,
        &candidates,
        "requirement or handler identity differs",
    )?;
    tamper::reject_construction_swap(inputs)
}

#[test]
fn actual_sdk_handler_branch_must_be_present_once() -> Result<(), String> {
    let inputs = fixture::load()?;
    let mut branches = inputs.branch_catalog.clone();
    let index = branches
        .branches
        .iter()
        .position(|b| b.branch_id == pins::OUTCOMES[0].branch_id)
        .ok_or("missing actual handler branch")?;
    let original = branches.branches.remove(index);
    tamper::reject_branches(inputs, &branches)?;
    branches.branches.insert(index, original.clone());
    branches.branches.push(original);
    tamper::reject_branches(inputs, &branches)
}

#[test]
fn actual_sdk_update_origin_is_required() -> Result<(), String> {
    let inputs = fixture::load()?;
    let mut actions = inputs.action_origins.clone();
    actions
        .actions
        .retain(|origin| origin.action_id != "AppAction::UpdateBuffer");
    let error = select(
        &inputs.source_leaf_candidates.candidates,
        &inputs.branch_catalog,
        &actions,
        &inputs.sources(),
        inputs.core.as_bytes(),
    )
    .err()
    .ok_or("missing origin accepted")?;
    assert!(
        error.contains("UpdateBuffer action origin is missing"),
        "{error}"
    );
    Ok(())
}

#[test]
fn actual_sdk_core_supplement_is_authenticated_without_extending_the_closure() -> Result<(), String>
{
    let inputs = fixture::load()?;
    let raw = inputs.sources();
    assert!(!raw.iter().any(|(path, _, _)| *path == pins::CORE_DOCUMENT));
    let root = crate::source_closure::fixed_reference::fixed_reference_root()?;
    let sdk = crate::source_closure::fixed_reference::SdkSourceRoot::open(root)?;
    source::verify_core(&inputs.source_closure, &raw, |path| sdk.read(path))?;
    assert_eq!(
        select(
            &inputs.source_leaf_candidates.candidates,
            &inputs.branch_catalog,
            &inputs.action_origins,
            &raw,
            inputs.core.as_bytes(),
        )?
        .len(),
        2
    );
    tamper::assert_core_boundary(inputs, &raw)?;
    inputs.assert_partition_unchanged()
}
