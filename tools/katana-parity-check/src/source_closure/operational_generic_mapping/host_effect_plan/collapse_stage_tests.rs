use super::attach_if_present;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidationContext;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate;

#[test]
fn attaches_only_exact_candidate_to_in_process_stage_and_rejects_duplicates() -> Result<(), String>
{
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load_with_paths(
        &context,
        &[
            "crates/katana-ui/src/app_action_types.rs",
            "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs",
            "crates/katana-ui/src/app/action/dispatch_tertiary.rs",
            "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
        ],
    )?;
    let relation =
        super::collapse_relation::build_from_sdk(&fixture.binding.structured, &fixture.branches)?;
    let candidate = fixture
        .binding
        .structured
        .candidates
        .iter()
        .find(|candidate| relation.matches_candidate(&candidate.identity_fingerprint))
        .ok_or("collapse relation candidate missing from immutable binding")?;
    let mut stages = stages_for(candidate);
    attach_if_present(&mut stages, &fixture.binding.structured, &fixture.branches)?;
    assert!(stages.in_process_host[0].collapse_relation.is_some());
    assert!(stages.native_external_host[0].collapse_relation.is_none());
    assert_duplicate_stage_rejected(candidate, &fixture)?;
    assert_nearby_candidate_ignored(candidate, &fixture)?;
    Ok(())
}

fn assert_duplicate_stage_rejected(
    candidate: &StructuredLeafCandidate,
    fixture: &OpenFixture,
) -> Result<(), String> {
    let mut stages = stages_for(candidate);
    stages
        .in_process_host
        .push(stage(candidate, "duplicate-leaf", "in_process_host_effect"));
    assert_eq!(
        stages.in_process_host[1].source_candidate_fingerprint,
        stages.in_process_host[0].source_candidate_fingerprint
    );
    assert!(
        attach_if_present(&mut stages, &fixture.binding.structured, &fixture.branches).is_err()
    );
    Ok(())
}

fn assert_nearby_candidate_ignored(
    candidate: &StructuredLeafCandidate,
    fixture: &OpenFixture,
) -> Result<(), String> {
    let mut stages = stages_for(candidate);
    stages.in_process_host[0]
        .source_candidate_fingerprint
        .push_str("-nearby");
    attach_if_present(&mut stages, &fixture.binding.structured, &fixture.branches)?;
    assert!(stages.in_process_host[0].collapse_relation.is_none());
    stages.in_process_host.clear();
    let mut candidates = fixture.binding.structured.clone();
    candidates.candidates.clear();
    attach_if_present(&mut stages, &candidates, &fixture.branches)?;
    assert!(stages.native_external_host[0].collapse_relation.is_none());
    Ok(())
}

fn stages_for(candidate: &StructuredLeafCandidate) -> super::super::HostEffectStages {
    super::super::HostEffectStages {
        in_process_host: vec![stage(candidate, "fixture-leaf", "in_process_host_effect")],
        native_external_host: vec![stage(
            candidate,
            "external-leaf",
            "native_external_host_effect",
        )],
    }
}

fn stage(
    candidate: &StructuredLeafCandidate,
    leaf_id: &str,
    effect_kind: &str,
) -> super::super::HostEffectStage {
    super::super::HostEffectStage {
        leaf_id: leaf_id.into(),
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        effect_kind: effect_kind.into(),
        source_branch_ids: Vec::new(),
        action_origin_ids: Vec::new(),
        source_action_route: candidate.route.clone(),
        requirement_binding: super::super::RequirementBindingAnchor::from(
            &candidate.requirement_binding,
        ),
        collapse_relation: None,
    }
}
