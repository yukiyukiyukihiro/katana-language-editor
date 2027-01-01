use super::support::{artifact_for_leaf, cleanup, manifest_for, read_json, temp_dir};
use super::{ConsumerJoinRecords, ExecutionKind, ExecutionRecordArtifact, StorybookArtifacts};
use crate::source_closure::artifact_model::LeafManifestArtifact;
use std::path::Path;

const PROFILES: [&str; 3] = ["macos-latest", "ubuntu-latest", "windows-latest"];
const LEAF: &str = "tab-group-leaf";
const STAGE: &str = "consumer-stage-0000";
const INTERACTION: &str = "context_menu";

#[test]
fn tab_group_leaf_joins_three_profiles_with_exact_bindings() -> Result<(), String> {
    let (manifest, root) = manifest_for(LEAF, &PROFILES)?;
    let staging = temp_dir("records-tab-group-three-profiles")?;
    records(&manifest, &PROFILES)?.write(&staging, &manifest)?;
    assert_manifest(&staging)?;
    assert_execution(&staging)?;
    assert_media(&staging)?;
    cleanup(root)?;
    cleanup(staging)
}

#[test]
fn tab_group_leaf_missing_linux_rejects_before_writing_records() -> Result<(), String> {
    let (manifest, root) = manifest_for(LEAF, &PROFILES)?;
    let staging = temp_dir("records-tab-group-missing-profile")?;
    let records = records(&manifest, &["macos-latest", "windows-latest"])?;
    let result = records.write(&staging, &manifest);
    assert_eq!(
        result,
        Err(format!(
            "consumer evidence is missing leaf {LEAF} for profile ubuntu-latest"
        ))
    );
    assert!(!staging.join("leaf-manifest.json").exists());
    assert!(!staging.join("execution-record.json").exists());
    assert!(!staging.join("storybook-artifacts.json").exists());
    cleanup(root)?;
    cleanup(staging)
}

fn records(
    manifest: &LeafManifestArtifact,
    profiles: &[&str],
) -> Result<ConsumerJoinRecords, String> {
    let mut records = ConsumerJoinRecords::new(manifest.leafs.clone());
    for (&profile, receipt) in profiles.iter().zip(['e', 'f', 'a']) {
        let (artifact, root) = artifact_for_leaf(profile, STAGE, LEAF, INTERACTION, receipt)?;
        let added = records.add_profile(profile, &artifact);
        cleanup(root)?;
        added?;
    }
    Ok(records)
}

fn assert_manifest(staging: &Path) -> Result<(), String> {
    let output: LeafManifestArtifact = read_json(&staging.join("leaf-manifest.json"))?;
    let [leaf] = output.leafs.as_slice() else {
        return Err("expected exactly one output tab-group leaf".into());
    };
    assert_eq!(leaf.leaf_id, LEAF);
    assert_eq!(leaf.required_profile_ids, PROFILES);
    assert_eq!(leaf.storybook_stage_id, STAGE);
    assert_eq!(leaf.status, "passing");
    assert_eq!(leaf.execution_id, None);
    Ok(())
}

fn assert_execution(staging: &Path) -> Result<(), String> {
    let output: ExecutionRecordArtifact = read_json(&staging.join("execution-record.json"))?;
    assert_eq!(output.executions.len(), PROFILES.len());
    for (execution, profile) in output.executions.iter().zip(PROFILES) {
        assert_eq!(
            execution.execution_id,
            format!("kuc-consumer:{profile}:{STAGE}")
        );
        assert_eq!(execution.execution_profile_id, profile);
        assert_eq!(execution.leaf_id, LEAF);
        assert_eq!(
            execution.action_route_signature,
            format!("kuc:{INTERACTION}")
        );
        assert!(matches!(
            execution.execution_kind,
            ExecutionKind::KucConsumerArtifact
        ));
        assert_eq!(execution.status, "passing");
    }
    Ok(())
}

fn assert_media(staging: &Path) -> Result<(), String> {
    let output: StorybookArtifacts = read_json(&staging.join("storybook-artifacts.json"))?;
    assert_eq!(output.artifacts.len(), PROFILES.len());
    for (story, profile) in output.artifacts.iter().zip(PROFILES) {
        assert_eq!(story.story_id, format!("consumer:{profile}:{STAGE}"));
        assert_eq!(story.profile_id, profile);
        assert_eq!(story.leaf_id, LEAF);
        assert_eq!(story.stage_id, STAGE);
        assert_eq!(story.media_path, format!("consumer/{profile}/{STAGE}.png"));
    }
    Ok(())
}
