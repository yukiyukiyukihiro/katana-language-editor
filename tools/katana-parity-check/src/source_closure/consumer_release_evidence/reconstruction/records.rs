use super::super::super::artifact_model::{
    KATANA_ADOPTION_ISSUE_URL, KatanaHostE2eRequirement, KatanaHostE2eState, LeafStatusRecord,
    StorybookArtifactEntry,
};
use super::super::super::execution_record_model::{ExecutionKind, ExecutionRecord};
use super::super::profiles::canonical_required_profile_ids;
use super::profile_stages::{ConsumerStageSnapshot, StageMap};

pub(super) struct ReconstructedRecords {
    pub(super) executions: Vec<ExecutionRecord>,
    pub(super) storybook: Vec<StorybookArtifactEntry>,
}

pub(super) fn reconstruct_leaf_records(
    leafs: &mut [LeafStatusRecord],
    stages: &StageMap,
) -> Result<ReconstructedRecords, String> {
    let mut executions = Vec::new();
    let mut storybook = Vec::new();
    for leaf in leafs {
        reconstruct_leaf(leaf, stages, &mut executions, &mut storybook)?;
    }
    Ok(ReconstructedRecords {
        executions,
        storybook,
    })
}

fn reconstruct_leaf(
    leaf: &mut LeafStatusRecord,
    stages: &StageMap,
    executions: &mut Vec<ExecutionRecord>,
    storybook: &mut Vec<StorybookArtifactEntry>,
) -> Result<(), String> {
    let required = canonical_required_profile_ids(&leaf.required_profile_ids)?;
    let stage_id = reconstruct_required_profiles(leaf, &required, stages, executions, storybook)?;
    leaf.host_e2e = KatanaHostE2eRequirement {
        state: KatanaHostE2eState::DownstreamRequired,
        adoption_issue_url: KATANA_ADOPTION_ISSUE_URL.to_owned(),
    };
    leaf.execution_id = None;
    leaf.storybook_stage_id =
        stage_id.ok_or_else(|| format!("leaf has no consumer stage: {}", leaf.leaf_id))?;
    leaf.status = "passing".into();
    Ok(())
}

fn reconstruct_required_profiles(
    leaf: &LeafStatusRecord,
    profiles: &[&str],
    stages: &StageMap,
    executions: &mut Vec<ExecutionRecord>,
    storybook: &mut Vec<StorybookArtifactEntry>,
) -> Result<Option<String>, String> {
    let mut stage_id = None;
    for profile_id in profiles {
        let current =
            reconstruct_profile_records(&leaf.leaf_id, profile_id, stages, executions, storybook)?;
        if stage_id
            .as_ref()
            .is_some_and(|expected| expected != &current)
        {
            return Err(format!(
                "consumer stage differs across profiles for leaf {}",
                leaf.leaf_id
            ));
        }
        stage_id.get_or_insert(current);
    }
    Ok(stage_id)
}

fn reconstruct_profile_records(
    leaf_id: &str,
    profile_id: &str,
    stages: &StageMap,
    executions: &mut Vec<ExecutionRecord>,
    storybook: &mut Vec<StorybookArtifactEntry>,
) -> Result<String, String> {
    let stage = stages
        .get(&(leaf_id.to_owned(), profile_id.to_owned()))
        .ok_or_else(|| {
            format!("consumer evidence is missing leaf {leaf_id} for profile {profile_id}")
        })?;
    append_reconstructed_records(profile_id, stage, executions, storybook);
    Ok(stage.stage_id.clone())
}

fn append_reconstructed_records(
    profile_id: &str,
    stage: &ConsumerStageSnapshot,
    executions: &mut Vec<ExecutionRecord>,
    storybook: &mut Vec<StorybookArtifactEntry>,
) {
    executions.push(ExecutionRecord {
        execution_kind: ExecutionKind::KucConsumerArtifact,
        execution_id: format!("kuc-consumer:{profile_id}:{}", stage.stage_id),
        execution_profile_id: profile_id.to_owned(),
        leaf_id: stage.leaf_id.clone(),
        action_route_signature: format!("kuc:{}", stage.interaction),
        status: "passing".into(),
    });
    storybook.push(StorybookArtifactEntry {
        story_id: format!("consumer:{profile_id}:{}", stage.stage_id),
        leaf_id: stage.leaf_id.clone(),
        stage_id: stage.stage_id.clone(),
        frame_record_id: stage.root_record_hash.clone(),
        media_path: format!("consumer/{profile_id}/{}.png", stage.stage_id),
        media_sha256: format!("sha256:{}", stage.media_sha256),
        profile_id: profile_id.to_owned(),
    });
}

pub(super) fn sort_executions(mut executions: Vec<ExecutionRecord>) -> Vec<ExecutionRecord> {
    executions.sort_by(|left, right| {
        left.leaf_id
            .cmp(&right.leaf_id)
            .then_with(|| left.execution_profile_id.cmp(&right.execution_profile_id))
    });
    executions
}

pub(super) fn sort_storybook(
    mut storybook: Vec<StorybookArtifactEntry>,
) -> Vec<StorybookArtifactEntry> {
    storybook.sort_by(|left, right| {
        left.leaf_id
            .cmp(&right.leaf_id)
            .then_with(|| left.profile_id.cmp(&right.profile_id))
    });
    storybook
}
