use std::collections::BTreeSet;

use super::artifact_validator::ArtifactValidationMode;
use super::leaf_host_e2e_validation;
use super::model::{
    ActionOrigin, ActionOriginsArtifact, BranchCatalogArtifact, LeafManifestArtifact,
    LeafStatusRecord,
};
use super::validator_helpers::{is_canonical_profile_set_list, is_placeholder, is_terminal_status};
mod branch_metadata;
#[path = "leaf_validation/profile_partition.rs"]
mod profile_partition;

use profile_partition::validate_required_profiles;

pub(super) fn validate(
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
    manifest: &LeafManifestArtifact,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) -> BTreeSet<String> {
    let leaf_ids = validate_leafs(actions, branches, manifest, mode, errors);
    validate_actions(actions, &leaf_ids, errors);
    branch_metadata::validate(
        branches,
        &leaf_ids,
        manifest.canonical_binding.branch_scopes.is_captured(),
        errors,
    );
    leaf_ids
}

fn validate_leafs(
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
    manifest: &LeafManifestArtifact,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) -> BTreeSet<String> {
    let mut unique = BTreeSet::new();
    for leaf in &manifest.leafs {
        if leaf.leaf_id.trim().is_empty() || is_placeholder(leaf.leaf_id.as_str()) {
            errors.push("leaf-manifest has placeholder leaf id".to_string());
        }
        validate_required_profiles(leaf, actions, branches, errors);
        if invalid_leaf_status_or_fields(leaf) {
            errors.push(format!(
                "leaf-manifest leaf {} has placeholder or invalid status/fields",
                leaf.leaf_id
            ));
        }
        leaf_host_e2e_validation::validate(leaf, mode, errors);
        unique.insert(leaf.leaf_id.clone());
    }
    if unique.is_empty() {
        errors.push("leaf-manifest has no leaves".to_string());
    }
    if unique.len() != manifest.leafs.len() {
        errors.push("leaf-manifest has duplicate leaf ids".to_string());
    }
    unique
}

fn invalid_leaf_status_or_fields(leaf: &LeafStatusRecord) -> bool {
    leaf.status.trim().is_empty()
        || is_placeholder(&leaf.status)
        || !is_terminal_status(&leaf.status)
        || is_unresolved(&leaf.kuc_component)
        || is_placeholder(&leaf.kle_opaque_transit)
        || is_placeholder(&leaf.kle_public_show_signature)
        || is_placeholder(&leaf.declared_effect_kind)
        || is_unresolved(&leaf.storybook_stage_id)
}

fn is_unresolved(value: &str) -> bool {
    value.trim_start().starts_with("unresolved:")
}

fn validate_actions(
    actions: &ActionOriginsArtifact,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    if !actions.unresolved_action_origins.is_empty() {
        errors.push(format!(
            "action-origins contains unresolved action origins: {}",
            actions.unresolved_action_origins.len()
        ));
    }
    for action in &actions.actions {
        validate_action_metadata(action, errors);
        for leaf_id in &action.kle_leafs {
            if !leaf_ids.contains(leaf_id) {
                errors.push(format!(
                    "action-origins action {} references unknown leaf {}",
                    action.action_id, leaf_id
                ));
            }
        }
        if action
            .construction_sites
            .iter()
            .any(|site| is_placeholder(site))
        {
            errors.push(format!(
                "action-origins action {} has placeholder construction site",
                action.action_id
            ));
        }
    }
}

fn validate_action_metadata(action: &ActionOrigin, errors: &mut Vec<String>) {
    if action.action_id.trim().is_empty()
        || action.origin_classification.trim().is_empty()
        || action.kle_leafs.is_empty()
        || is_placeholder(&action.action_id)
    {
        errors.push("action-origins has placeholder or missing action metadata".to_string());
    }
    if !is_canonical_profile_set_list(&action.active_profile_ids) {
        errors.push(format!(
            "action-origins action {} has invalid/missing profile list",
            action.action_id
        ));
    }
}

#[cfg(test)]
pub(in crate::source_closure) fn required_profile_errors_for_test(
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
) -> Vec<String> {
    let mut errors = Vec::new();
    profile_partition::validate_required_profiles(leaf, actions, branches, &mut errors);
    errors
}
