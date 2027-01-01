use std::collections::BTreeSet;

use super::super::model::{
    LeafManifestArtifact, LeafStatusRecord, StorybookArtifactEntry, StorybookArtifacts,
};
use super::super::validator_helpers::{duplicates, is_canonical_profile_set, is_placeholder};

pub(super) fn validate_storybook_records(
    storybook: &StorybookArtifacts,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    if duplicates(
        storybook
            .artifacts
            .iter()
            .map(|artifact| &artifact.story_id),
    ) {
        errors.push("storybook-artifacts has duplicate story ids".to_string());
    }
    if storybook.artifacts.is_empty() {
        errors.push("storybook-artifacts has no entries".to_string());
    }
    for artifact in &storybook.artifacts {
        validate_storybook_artifact(artifact, leaf_ids, errors);
    }
    validate_storybook_coverage(storybook, leaf_manifest, leaf_ids, errors);
}

fn validate_storybook_artifact(
    artifact: &StorybookArtifactEntry,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    validate_storybook_fields(artifact, errors);
    if !is_canonical_profile_set(&artifact.profile_id) {
        errors.push(format!(
            "storybook-artifacts story {} has invalid profile",
            artifact.story_id
        ));
    }
    if !leaf_ids.contains(&artifact.leaf_id) {
        errors.push(format!(
            "storybook-artifacts story {} references unknown leaf {}",
            artifact.story_id, artifact.leaf_id
        ));
    }
}

fn validate_storybook_fields(artifact: &StorybookArtifactEntry, errors: &mut Vec<String>) {
    if artifact.story_id.trim().is_empty()
        || artifact.leaf_id.trim().is_empty()
        || artifact.stage_id.trim().is_empty()
        || artifact.frame_record_id.trim().is_empty()
        || artifact.media_sha256.trim().is_empty()
    {
        errors.push(format!(
            "storybook-artifacts has invalid story {}",
            artifact.story_id
        ));
    }
    if is_placeholder(artifact.media_sha256.as_str()) {
        errors.push(format!(
            "storybook-artifacts has placeholder media hash {}",
            artifact.story_id
        ));
    }
}

fn validate_storybook_coverage(
    storybook: &StorybookArtifacts,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let covered_leaf_ids = storybook
        .artifacts
        .iter()
        .map(|artifact| artifact.leaf_id.as_str())
        .collect::<BTreeSet<_>>();
    for leaf_id in leaf_ids {
        if !covered_leaf_ids.contains(leaf_id.as_str()) {
            errors.push(format!(
                "storybook-artifacts is missing required leaf artifact: {leaf_id}"
            ));
        }
    }
    for leaf in &leaf_manifest.leafs {
        validate_leaf_storybook_coverage(storybook, leaf, errors);
    }
}

fn validate_leaf_storybook_coverage(
    storybook: &StorybookArtifacts,
    leaf: &LeafStatusRecord,
    errors: &mut Vec<String>,
) {
    let leaf_artifacts = storybook
        .artifacts
        .iter()
        .filter(|artifact| artifact.leaf_id == leaf.leaf_id)
        .collect::<Vec<_>>();
    validate_leaf_storybook_stage(leaf, &leaf_artifacts, errors);
    let required_profiles = leaf
        .required_profile_ids
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    validate_leaf_storybook_profiles(leaf, &leaf_artifacts, errors);
    validate_leaf_storybook_artifacts(leaf, leaf_artifacts, &required_profiles, errors);
}

fn validate_leaf_storybook_stage(
    leaf: &LeafStatusRecord,
    leaf_artifacts: &[&StorybookArtifactEntry],
    errors: &mut Vec<String>,
) {
    if !leaf_artifacts
        .iter()
        .any(|artifact| artifact.stage_id == leaf.storybook_stage_id)
    {
        errors.push(format!(
            "storybook-artifacts is missing declared stage {} for leaf {}",
            leaf.storybook_stage_id, leaf.leaf_id
        ));
    }
}

fn validate_leaf_storybook_profiles(
    leaf: &LeafStatusRecord,
    leaf_artifacts: &[&StorybookArtifactEntry],
    errors: &mut Vec<String>,
) {
    for profile_id in &leaf.required_profile_ids {
        if !leaf_artifacts.iter().any(|artifact| {
            artifact.stage_id == leaf.storybook_stage_id && artifact.profile_id == *profile_id
        }) {
            errors.push(format!(
                "storybook-artifacts is missing required profile {profile_id} for leaf {}",
                leaf.leaf_id
            ));
        }
    }
}

fn validate_leaf_storybook_artifacts<'a>(
    leaf: &LeafStatusRecord,
    leaf_artifacts: impl IntoIterator<Item = &'a StorybookArtifactEntry>,
    required_profiles: &BTreeSet<&str>,
    errors: &mut Vec<String>,
) {
    for artifact in leaf_artifacts {
        if artifact.stage_id != leaf.storybook_stage_id {
            errors.push(format!(
                "storybook-artifacts has undeclared stage {} for leaf {}",
                artifact.stage_id, leaf.leaf_id
            ));
        }
        if !required_profiles.contains(artifact.profile_id.as_str()) {
            errors.push(format!(
                "storybook-artifacts has undeclared profile {} for leaf {}",
                artifact.profile_id, leaf.leaf_id
            ));
        }
    }
}
