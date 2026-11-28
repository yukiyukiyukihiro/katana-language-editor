use super::{
    HostEffectStages,
    binding_intake::reorder::{ReorderRoute, classify},
    valid_digest,
};

#[derive(serde::Serialize)]
struct StageIdentity<'a> {
    expected_leaf_id: &'a str,
    expected_source_candidate_fingerprint: &'a str,
}

pub(super) fn selection_json(
    stages: &HostEffectStages,
    case: ReorderRoute,
) -> Result<String, String> {
    let mut matches = stages
        .in_process_host
        .iter()
        .filter(|stage| classify(stage) == Some(case));
    let stage = matches
        .next()
        .ok_or("no reviewed in-process stage for the host effect case")?;
    if matches.next().is_some() {
        return Err("multiple reviewed in-process stages for the host effect case".into());
    }
    let fingerprint = stage.source_candidate_fingerprint.as_str();
    if !valid_digest(fingerprint)
        || stage.leaf_id.strip_prefix("source-candidate:") != Some(fingerprint)
    {
        return Err("reviewed host effect stage has a noncanonical identity".into());
    }
    serde_json::to_string(&StageIdentity {
        expected_leaf_id: &stage.leaf_id,
        expected_source_candidate_fingerprint: fingerprint,
    })
    .map_err(|error| format!("failed to serialize host effect stage identity: {error}"))
}

#[cfg(test)]
#[path = "stage_cli_tests.rs"]
mod cli_tests;
