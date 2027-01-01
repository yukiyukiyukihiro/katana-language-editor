use super::files;
use super::model::{
    EVIDENCE_FILE, Evidence, EvidenceStage, INITIAL_ROOT_REVISION, KUC_STAGE_PREFIX, Plan,
};
use super::plan_validation::{KUC_INTERACTIONS, validate_evidence_header, validate_plan};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn validate_profile_artifact(
    plan_bytes: &[u8],
    artifact_dir: &Path,
) -> Result<(Evidence, BTreeSet<String>), String> {
    let plan: Plan = serde_json::from_slice(plan_bytes)
        .map_err(|error| format!("consumer artifact plan is invalid: {error}"))?;
    validate_plan(&plan)?;
    let root = files::safe_root(artifact_dir)?;
    let evidence: Evidence = files::read_json(&root, EVIDENCE_FILE, "consumer artifact evidence")?;
    validate_evidence_header(&plan, &evidence)?;
    let stages = index_evidence(&plan, &evidence)?;
    let mut receipts = BTreeSet::new();
    for stage in stages.values() {
        files::validate_stage(&root, stage, &mut receipts)?;
    }
    Ok((evidence, receipts))
}

fn index_evidence<'a>(
    plan: &Plan,
    evidence: &'a Evidence,
) -> Result<BTreeMap<&'a str, &'a EvidenceStage>, String> {
    let expected = plan
        .stages
        .iter()
        .map(|stage| (stage.leaf_id.as_str(), stage.interaction.as_str()))
        .collect::<BTreeMap<_, _>>();
    let mut actual = BTreeMap::new();
    let mut stage_ids = BTreeSet::new();
    let mut media_paths = BTreeSet::new();
    for (index, stage) in evidence.stages.iter().enumerate() {
        validate_indexed_stage(plan, &expected, index, stage)?;
        index_stage(stage, &mut actual, &mut stage_ids, &mut media_paths)?;
    }
    if actual.len() != expected.len() {
        return Err("consumer artifact evidence does not cover the plan one-to-one".into());
    }
    Ok(actual)
}

fn validate_indexed_stage(
    plan: &Plan,
    expected: &BTreeMap<&str, &str>,
    index: usize,
    stage: &EvidenceStage,
) -> Result<(), String> {
    validate_stage_identity(plan, index, stage)?;
    validate_stage_interaction(expected, stage)?;
    validate_stage_media_path(stage)
}

fn validate_stage_identity(plan: &Plan, index: usize, stage: &EvidenceStage) -> Result<(), String> {
    let expected_stage = format!("{KUC_STAGE_PREFIX}{index:04}");
    let expected_revision = INITIAL_ROOT_REVISION + index as u64;
    if stage.stage_id != expected_stage || stage.root_revision != expected_revision {
        return Err(format!(
            "consumer artifact stage order or identity differs at index {index}"
        ));
    }
    let planned = plan
        .stages
        .get(index)
        .ok_or_else(|| "consumer artifact evidence has extra stages".to_string())?;
    if stage.leaf_id != planned.leaf_id || stage.interaction != planned.interaction {
        return Err(format!(
            "consumer artifact stage order differs at index {index}"
        ));
    }
    Ok(())
}

fn validate_stage_interaction(
    expected: &BTreeMap<&str, &str>,
    stage: &EvidenceStage,
) -> Result<(), String> {
    let Some(expected_interaction) = expected.get(stage.leaf_id.as_str()) else {
        return Err(format!(
            "consumer artifact evidence has unknown leaf: {}",
            stage.leaf_id
        ));
    };
    if *expected_interaction != stage.interaction
        || !KUC_INTERACTIONS.contains(&stage.interaction.as_str())
    {
        return Err(format!(
            "consumer artifact interaction differs for leaf: {}",
            stage.leaf_id
        ));
    }
    if stage.leaf_id.trim().is_empty() || stage.stage_id.trim().is_empty() {
        return Err("consumer artifact evidence contains an empty stage field".into());
    }
    Ok(())
}

fn validate_stage_media_path(stage: &EvidenceStage) -> Result<(), String> {
    let expected_media = format!("{}.png", stage.stage_id);
    if stage.media_path != expected_media {
        return Err(format!(
            "consumer artifact media path differs for stage: {}",
            stage.stage_id
        ));
    }
    Ok(())
}

fn index_stage<'a>(
    stage: &'a EvidenceStage,
    actual: &mut BTreeMap<&'a str, &'a EvidenceStage>,
    stage_ids: &mut BTreeSet<&'a str>,
    media_paths: &mut BTreeSet<&'a str>,
) -> Result<(), String> {
    if actual.insert(stage.leaf_id.as_str(), stage).is_some()
        || !stage_ids.insert(stage.stage_id.as_str())
        || !media_paths.insert(stage.media_path.as_str())
    {
        return Err("consumer artifact evidence has duplicate leaf, stage, or media".into());
    }
    Ok(())
}
