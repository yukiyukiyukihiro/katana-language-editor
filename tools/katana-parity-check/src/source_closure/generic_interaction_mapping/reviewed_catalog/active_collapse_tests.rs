use super::{
    DISPATCH, GenericInteractionMapping, GenericInteractionMappingEntry, inspect, review_entry,
    validation,
};
use crate::source_closure::{
    generic_interaction_mapping::DeclaredEffectKind,
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
};

const PATHS: &[&str] = &[
    "crates/katana-ui/src/app_action_types.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs",
    "crates/katana-ui/src/app/action/dispatch_tertiary.rs",
    "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
];

#[test]
fn active_collapse_maps_only_the_fixed_sdk_candidate() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load_with_paths(&context, PATHS)?;
    let sources = fixture.binding.branch_scopes.validated_source_bytes(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let entry = inspect(&fixture.binding, &fixture.branches, &sources)?;
    assert_mapping_identity(&fixture, &entry)?;
    assert_catalog_entry_replaced(&fixture, &sources, &entry)?;
    let mut changed_sources = sources.clone();
    let dispatch = changed_sources
        .iter_mut()
        .find(|(path, _, _)| *path == DISPATCH)
        .ok_or("expected fixed dispatch source")?;
    dispatch.2 = "fn different_dispatch() {}";
    assert!(inspect(&fixture.binding, &fixture.branches, &changed_sources).is_err());
    let mut altered = fixture.binding.clone();
    let candidate = altered
        .structured
        .candidates
        .iter_mut()
        .find(|candidate| candidate.identity_fingerprint == entry.source_candidate_fingerprint)
        .ok_or("expected fixed collapse candidate")?;
    candidate.route.action_variant.push_str("Different");
    assert!(inspect(&altered, &fixture.branches, &sources).is_err());
    Ok(())
}

fn assert_catalog_entry_replaced(
    fixture: &OpenFixture,
    sources: &[(&str, &str, &str)],
    reviewed: &GenericInteractionMappingEntry,
) -> Result<(), String> {
    let mut original = reviewed.clone();
    original.kle_opaque_transit.clear();
    let mut tabs = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings: vec![original],
    };
    review_entry(&mut tabs, &fixture.binding, &fixture.branches, sources)?;
    let [entry] = tabs.mappings.as_slice() else {
        return Err("review changed the mapped candidate population".into());
    };
    assert_eq!(
        entry.source_candidate_fingerprint,
        reviewed.source_candidate_fingerprint
    );
    assert_eq!(entry.kle_opaque_transit, reviewed.kle_opaque_transit);
    tabs.mappings.push(reviewed.clone());
    assert!(review_entry(&mut tabs, &fixture.binding, &fixture.branches, sources).is_err());
    Ok(())
}

fn assert_mapping_identity(
    fixture: &OpenFixture,
    entry: &crate::source_closure::generic_interaction_mapping::GenericInteractionMappingEntry,
) -> Result<(), String> {
    assert_eq!(
        entry.declared_effect_kind,
        DeclaredEffectKind::InProcessHost
    );
    assert_eq!(
        entry.action_origin_id,
        "katana:AppAction::ToggleCollapseTabGroup"
    );
    let leaves = fixture.binding.project_leafs(&fixture.branches)?;
    let leaf = leaves
        .iter()
        .find(|leaf| leaf.source_candidate_fingerprint == entry.source_candidate_fingerprint)
        .ok_or("mapping has no fixed projected leaf")?;
    assert_eq!(entry.required_profile_ids, leaf.required_profile_ids);
    assert_eq!(entry.requirement_origin_span, leaf.requirement_origin.span);
    let candidate = fixture
        .binding
        .structured
        .candidates
        .iter()
        .find(|candidate| candidate.identity_fingerprint == entry.source_candidate_fingerprint)
        .ok_or("mapping has no fixed candidate")?;
    assert_eq!(
        entry.source_branch_id,
        candidate.requirement_binding.branch_id
    );
    Ok(())
}
