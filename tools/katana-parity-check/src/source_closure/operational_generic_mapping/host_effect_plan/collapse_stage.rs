use super::{HostEffectStage, HostEffectStages, valid_digest};
use crate::source_closure::{
    artifact_model::BranchCatalogArtifact, requirement_diagnostic::collapse_relation,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct CollapseIdentity<'a> {
    pub(super) expected_leaf_id: &'a str,
    pub(super) expected_source_candidate_fingerprint: &'a str,
}

pub(super) fn matches_reviewed_stage(stage: &HostEffectStage) -> bool {
    stage.effect_kind == "in_process_host_effect"
        && stage.source_action_route.action_variant == "ToggleCollapseTabGroup"
        && stage
            .collapse_relation
            .as_ref()
            .is_some_and(|relation| relation.matches_candidate(&stage.source_candidate_fingerprint))
}

pub(super) fn select(stages: &HostEffectStages) -> Result<CollapseIdentity<'_>, String> {
    let mut matches = stages
        .in_process_host
        .iter()
        .filter(|stage| matches_reviewed_stage(stage));
    let stage = matches
        .next()
        .ok_or("no reviewed in-process collapse stage")?;
    if matches.next().is_some() {
        return Err("multiple reviewed in-process collapse stages".into());
    }
    let fingerprint = stage.source_candidate_fingerprint.as_str();
    if !valid_digest(fingerprint)
        || stage.leaf_id.strip_prefix("source-candidate:") != Some(fingerprint)
    {
        return Err("reviewed collapse stage has a noncanonical identity".into());
    }
    Ok(CollapseIdentity {
        expected_leaf_id: &stage.leaf_id,
        expected_source_candidate_fingerprint: fingerprint,
    })
}

pub(super) fn selection_json(stages: &HostEffectStages) -> Result<String, String> {
    let identity = select(stages)?;
    serde_json::to_string(&identity)
        .map_err(|error| format!("failed to serialize collapse identity: {error}"))
}

pub(super) fn attach_if_present(
    stages: &mut HostEffectStages,
    candidates: &StructuredLeafCandidatesReport,
    branches: &BranchCatalogArtifact,
) -> Result<(), String> {
    if !stages
        .in_process_host
        .iter()
        .any(|stage| stage.source_action_route.action_variant == "ToggleCollapseTabGroup")
    {
        return Ok(());
    }

    let relation = collapse_relation::build_from_sdk(candidates, branches)?;
    let matches = stages
        .in_process_host
        .iter()
        .enumerate()
        .filter_map(|(index, stage)| {
            (stage.source_action_route.action_variant == "ToggleCollapseTabGroup"
                && relation.matches_candidate(&stage.source_candidate_fingerprint))
            .then_some(index)
        })
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [] => Ok(()),
        [index] => {
            stages.in_process_host[*index].collapse_relation = Some(relation);
            Ok(())
        }
        _ => Err("duplicate in-process stages for collapse relation candidate".into()),
    }
}

#[cfg(test)]
#[path = "collapse_stage_tests.rs"]
mod tests;
