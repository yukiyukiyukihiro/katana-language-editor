use serde::Serialize;

use crate::source_closure::{
    operational_input::FIXED_KATANA_REVISION,
    source_action_binding::{SourceActionFact, SourceActionRouteCandidate},
};

use super::super::super::RequirementBindingAnchor;
use super::*;

/* WHY: 実媒体の証明と混同せず、このfixtureでは受理条件だけを検査する。 */
#[derive(Serialize)]
struct BindingFixture<'a> {
    schema: &'static str,
    case: &'static str,
    katana_revision: &'static str,
    source: [DecisionFixture<'a>; 1],
    artifacts: std::collections::BTreeMap<String, String>,
}

#[derive(Serialize)]
struct DecisionFixture<'a> {
    path: &'a str,
    start_line: usize,
    end_line: usize,
    source_sha256: &'a str,
    excerpt_sha256: &'static str,
}

fn binding<'a>(stage: &'a HostEffectStage, case: &'static str) -> BindingFixture<'a> {
    let anchor = &stage.requirement_binding;
    BindingFixture {
        schema: "kle.functional-source-binding-diagnostic.v2",
        case,
        katana_revision: FIXED_KATANA_REVISION,
        source: [DecisionFixture {
            path: &anchor.source_path,
            start_line: anchor.span_start_line,
            end_line: anchor.span_end_line,
            source_sha256: &anchor.source_sha256,
            excerpt_sha256: "sha256:synthetic-decision-excerpt",
        }],
        artifacts: Default::default(),
    }
}

fn stage(
    candidate: &str,
    branch: &str,
    (start, end): (usize, usize),
    construction_span: &str,
) -> HostEffectStage {
    let construction = SourceActionFact {
        path: DRAG_SOURCE.into(),
        sha256: DRAG_SHA256.into(),
        span: construction_span.into(),
    };
    HostEffectStage {
        leaf_id: "unit-leaf".into(),
        source_candidate_fingerprint: candidate.into(),
        effect_kind: "in_process_host_effect".into(),
        source_branch_ids: vec![branch.into()],
        action_origin_ids: vec!["katana:AppAction::ReorderDocument".into()],
        source_action_route: SourceActionRouteCandidate {
            action_variant: "ReorderDocument".into(),
            definition: construction.clone(),
            dispatch: construction.clone(),
            dispatch_variant_pattern: construction.clone(),
            construction,
            requirement_binding_ids: vec![],
            branch_span_precision: "line_level_only; same_line_nesting_not_proven".into(),
        },
        requirement_binding: RequirementBindingAnchor {
            source_path: DRAG_SOURCE.into(),
            source_sha256: DRAG_SHA256.into(),
            span_start_line: start,
            span_end_line: end,
            source_excerpt_sha256: CATALOG_EXCERPT.into(),
        },
        collapse_relation: None,
    }
}

fn transfer() -> HostEffectStage {
    stage(
        TRANSFER_CANDIDATE,
        TRANSFER_BRANCH,
        TRANSFER_SPAN,
        TRANSFER_CONSTRUCTION,
    )
}

fn ungroup() -> HostEffectStage {
    stage(
        UNGROUP_CANDIDATE,
        UNGROUP_BRANCH,
        UNGROUP_SPAN,
        UNGROUP_CONSTRUCTION,
    )
}

fn bytes(fixture: &BindingFixture<'_>) -> Result<Vec<u8>, String> {
    serde_json::to_vec(fixture).map_err(|error| error.to_string())
}

#[test]
fn accepts_paired_transfer_and_ungroup() -> Result<(), String> {
    let transfer = transfer();
    let ungroup = ungroup();
    validate(&transfer, &bytes(&binding(&transfer, TRANSFER_CASE))?)?;
    validate(&ungroup, &bytes(&binding(&ungroup, UNGROUP_CASE))?)
}

#[test]
fn rejects_crossed_bindings_and_case_labels() -> Result<(), String> {
    let transfer = transfer();
    let ungroup = ungroup();
    assert!(validate(&transfer, &bytes(&binding(&ungroup, UNGROUP_CASE))?).is_err());
    assert!(validate(&ungroup, &bytes(&binding(&transfer, TRANSFER_CASE))?).is_err());
    assert!(validate(&transfer, &bytes(&binding(&transfer, UNGROUP_CASE))?).is_err());
    assert!(validate(&ungroup, &bytes(&binding(&ungroup, TRANSFER_CASE))?).is_err());
    Ok(())
}

#[test]
fn rejects_unknown_candidate_and_unknown_wrong_or_multiple_branches() -> Result<(), String> {
    let evidence = bytes(&binding(&ungroup(), UNGROUP_CASE))?;
    let mut stage = ungroup();
    stage.source_candidate_fingerprint = "sha256:unknown".into();
    assert!(validate(&stage, &evidence).is_err());
    for branches in [
        vec!["branch:unknown".into()],
        vec![TRANSFER_BRANCH.into()],
        vec![UNGROUP_BRANCH.into(), TRANSFER_BRANCH.into()],
    ] {
        let mut stage = ungroup();
        stage.source_branch_ids = branches;
        assert!(validate(&stage, &evidence).is_err());
    }
    Ok(())
}

#[test]
fn rejects_wrong_effect_and_extra_action_origin() -> Result<(), String> {
    let evidence = bytes(&binding(&ungroup(), UNGROUP_CASE))?;
    for effect in ["native_external_host_effect", "unknown_effect"] {
        let mut stage = ungroup();
        stage.effect_kind = effect.into();
        assert!(validate(&stage, &evidence).is_err());
    }
    let mut stage = ungroup();
    stage
        .action_origin_ids
        .push("katana:AppAction::Other".into());
    assert!(validate(&stage, &evidence).is_err());
    Ok(())
}

#[test]
fn rejects_wrong_digests_and_decision_span() -> Result<(), String> {
    let stage = ungroup();
    let mut evidence = binding(&stage, UNGROUP_CASE);
    evidence.source[0].source_sha256 = "sha256:wrong";
    assert!(validate(&stage, &bytes(&evidence)?).is_err());

    let mut stage = ungroup();
    stage.requirement_binding.source_sha256 = "sha256:wrong".into();
    assert!(validate(&stage, &bytes(&binding(&stage, UNGROUP_CASE))?).is_err());
    let mut stage = ungroup();
    stage.requirement_binding.source_excerpt_sha256 = "sha256:wrong".into();
    assert!(validate(&stage, &bytes(&binding(&stage, UNGROUP_CASE))?).is_err());
    let mut stage = ungroup();
    stage.requirement_binding.span_start_line = 94;
    assert!(validate(&stage, &bytes(&binding(&stage, UNGROUP_CASE))?).is_err());
    Ok(())
}

#[test]
fn rejects_transfer_construction_for_ungroup() -> Result<(), String> {
    let evidence = bytes(&binding(&ungroup(), UNGROUP_CASE))?;
    let mut stage = ungroup();
    stage.source_action_route.construction.span = TRANSFER_CONSTRUCTION.into();
    assert!(validate(&stage, &evidence).is_err());
    Ok(())
}

#[test]
fn rejects_unreviewed_transfer_construction_even_with_matching_branch_and_media()
-> Result<(), String> {
    let evidence = bytes(&binding(&transfer(), TRANSFER_CASE))?;
    for (path, digest, span) in [
        (DRAG_SOURCE, DRAG_SHA256, UNGROUP_CONSTRUCTION),
        ("different.rs", DRAG_SHA256, TRANSFER_CONSTRUCTION),
        (DRAG_SOURCE, CATALOG_EXCERPT, TRANSFER_CONSTRUCTION),
    ] {
        let mut stage = transfer();
        stage.source_action_route.construction.path = path.into();
        stage.source_action_route.construction.sha256 = digest.into();
        stage.source_action_route.construction.span = span.into();
        assert!(classify(&stage).is_none());
        assert!(validate(&stage, &evidence).is_err());
    }
    Ok(())
}

#[path = "stage_selection_tests.rs"]
mod stage_selection_tests;
