use super::{attach_if_present, select, selection_json};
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
    assert_selection_contract(candidate, &fixture)?;
    assert_duplicate_stage_rejected(candidate, &fixture)?;
    assert_nearby_candidate_ignored(candidate, &fixture)?;
    Ok(())
}

fn assert_selection_contract(
    candidate: &StructuredLeafCandidate,
    fixture: &OpenFixture,
) -> Result<(), String> {
    let leaf_id = format!("source-candidate:{}", candidate.identity_fingerprint);
    let mut stages = stages_for(candidate);
    stages.in_process_host[0].leaf_id.clone_from(&leaf_id);
    assert!(
        select(&stages).is_err(),
        "action variant alone is not reviewed"
    );
    attach_if_present(&mut stages, &fixture.binding.structured, &fixture.branches)?;
    assert_selection_json(&stages, candidate, &leaf_id)?;
    assert_selection_ambiguity(candidate, fixture, &mut stages)?;
    assert_selection_identity_changes(stages, leaf_id);
    Ok(())
}

fn assert_selection_json(
    stages: &super::super::HostEffectStages,
    candidate: &StructuredLeafCandidate,
    leaf_id: &str,
) -> Result<(), String> {
    let output = selection_json(stages)?;
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&output).map_err(|error| error.to_string())?,
        serde_json::json!({
            "expected_leaf_id": leaf_id,
            "expected_source_candidate_fingerprint": candidate.identity_fingerprint,
        })
    );
    Ok(())
}

fn assert_selection_ambiguity(
    candidate: &StructuredLeafCandidate,
    fixture: &OpenFixture,
    stages: &mut super::super::HostEffectStages,
) -> Result<(), String> {
    let mut duplicate = stages_for(candidate);
    duplicate.in_process_host[0]
        .leaf_id
        .clone_from(&stages.in_process_host[0].leaf_id);
    attach_if_present(
        &mut duplicate,
        &fixture.binding.structured,
        &fixture.branches,
    )?;
    stages
        .in_process_host
        .append(&mut duplicate.in_process_host);
    assert!(select(stages).is_err(), "ambiguous reviewed stage");
    let _ = stages.in_process_host.pop();
    Ok(())
}

fn assert_selection_identity_changes(mut stages: super::super::HostEffectStages, leaf_id: String) {
    stages.in_process_host[0].leaf_id.push_str("-changed");
    assert!(select(&stages).is_err(), "noncanonical leaf");
    stages.in_process_host[0].leaf_id = leaf_id;
    stages.in_process_host[0]
        .source_candidate_fingerprint
        .push_str("-changed");
    assert!(select(&stages).is_err(), "different relation candidate");
    stages.in_process_host.clear();
    assert!(select(&stages).is_err(), "native is not in-process");
}

#[test]
fn selection_cli_does_not_admit_uploaded_plan_as_input() {
    let args = ["select-host-effect-collapse", "--plan", "uploaded.json"].map(str::to_owned);
    assert!(matches!(
        crate::source_closure::operational_lifecycle::run_cli(&args),
        Err(error) if error == "unknown source-closure option: --plan"
    ));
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
