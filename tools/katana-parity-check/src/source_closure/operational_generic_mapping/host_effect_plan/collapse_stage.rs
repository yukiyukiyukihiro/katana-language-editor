use super::HostEffectStages;
use crate::source_closure::{
    artifact_model::BranchCatalogArtifact, requirement_diagnostic::collapse_relation,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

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
