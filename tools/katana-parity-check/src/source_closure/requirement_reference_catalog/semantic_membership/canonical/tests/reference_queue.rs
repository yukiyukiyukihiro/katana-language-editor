#![cfg(test)]

use super::source_reference::assert_valid;
use super::*;

#[test]
fn shared_queue_preserves_full_parent_populations_from_fixed_sdk() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    assert_valid(&fixture, &fixture.binding, &fixture.source_bytes, &context)?;
    let state = crate::source_closure::requirement_diagnostic::reference_queue_state(
        fixed_reference_root()?,
    )?;
    assert_queue_population(&fixture, &state)
}

fn assert_queue_population(fixture: &OpenFixture, state: &ScanState) -> Result<(), String> {
    same_records(&reference_fixture::files(state), &fixture.source.files)?;
    same_records(&state.unresolved_edges, &fixture.source.unresolved_edges)?;
    let sources = fixture.scopes.validated_source_bytes(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let branches =
        crate::source_closure::branch_catalog::materialize_captured_branch_catalog_with_profiles(
            fixture.source.root.clone(),
            state,
            &fixture.source.profiles,
            &sources,
        )?;
    same_records(&branches, &fixture.branches)?;
    let t2 = crate::source_closure::requirement_binding::RequirementBindingResult::build(
        &fixture.binding.inventory.entries(),
        &fixture.source,
        &branches,
    )?;
    same_records(&t2, &fixture.binding.t2)?;
    assert_queue_actions(fixture, state, &branches, &t2)
}

fn assert_queue_actions(
    fixture: &OpenFixture,
    state: &ScanState,
    branches: &BranchCatalogArtifact,
    t2: &crate::source_closure::requirement_binding::RequirementBindingResult,
) -> Result<(), String> {
    let t3 = crate::source_closure::source_action_binding::SourceActionBindingReport::build(
        state,
        &fixture.source,
        t2,
    )?;
    let structured =
        crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport::build(
            &fixture.source,
            branches,
            t2,
            &t3,
        )?;
    same_records(&t3, &fixture.binding.t3)?;
    same_records(&structured, &fixture.binding.structured)
}

fn same_records<T: serde::Serialize>(actual: &T, expected: &T) -> Result<(), String> {
    assert_eq!(
        serde_json::to_vec(actual).map_err(|e| e.to_string())?,
        serde_json::to_vec(expected).map_err(|e| e.to_string())?
    );
    Ok(())
}
