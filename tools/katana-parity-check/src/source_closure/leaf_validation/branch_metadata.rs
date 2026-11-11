use std::collections::BTreeSet;

use super::profile_partition::{
    has_authenticated_profile_partition, has_complete_profile_partition,
};
use crate::source_closure::{
    model::{BranchCatalogArtifact, BranchRecord},
    validator_helpers::{duplicates, is_placeholder, kle_mounted_in_katana},
};

pub(super) fn validate(
    branches: &BranchCatalogArtifact,
    leaf_ids: &BTreeSet<String>,
    authenticated_scopes: bool,
    errors: &mut Vec<String>,
) {
    validate_catalog_header(branches, errors);
    for branch in &branches.branches {
        validate_branch(branch, leaf_ids, authenticated_scopes, errors);
    }
}

fn validate_catalog_header(branches: &BranchCatalogArtifact, errors: &mut Vec<String>) {
    if !branches.unclassified_branch_ids.is_empty() {
        errors.push(format!(
            "branch-catalog contains unclassified branches: {}",
            branches.unclassified_branch_ids.len()
        ));
    }
    if branches.branches.is_empty() {
        errors.push("branch-catalog has no branch entries".to_string());
    }
    if duplicates(branches.branches.iter().map(|branch| &branch.branch_id)) {
        errors.push("branch-catalog contains duplicate branch ids".to_string());
    }
}

fn validate_branch(
    branch: &BranchRecord,
    leaf_ids: &BTreeSet<String>,
    authenticated_scopes: bool,
    errors: &mut Vec<String>,
) {
    validate_branch_identity(branch, errors);
    validate_branch_profiles(branch, authenticated_scopes, errors);
    validate_branch_host_ownership(branch, errors);
    validate_branch_span(branch, errors);
    validate_branch_outcomes(branch, leaf_ids, errors);
}

fn validate_branch_identity(branch: &BranchRecord, errors: &mut Vec<String>) {
    if branch.branch_id.trim().is_empty()
        || branch.file.trim().is_empty()
        || branch.symbol.trim().is_empty()
        || is_placeholder(branch.branch_id.as_str())
        || is_placeholder(branch.file.as_str())
        || is_placeholder(branch.symbol.as_str())
    {
        errors.push(format!(
            "branch-catalog branch {} has placeholder fields",
            branch.branch_id
        ));
    }
}

fn validate_branch_host_ownership(branch: &BranchRecord, errors: &mut Vec<String>) {
    if kle_mounted_in_katana(branch.file.as_str()) {
        errors.push("branch-catalog asserts KLE mounted inside KatanA source files".to_string());
    }
}

fn validate_branch_profiles(
    branch: &BranchRecord,
    authenticated_scopes: bool,
    errors: &mut Vec<String>,
) {
    let valid_partition = if authenticated_scopes {
        has_authenticated_profile_partition(
            &branch.active_profile_ids,
            &branch.inactive_profile_predicates,
        )
    } else {
        has_complete_profile_partition(
            &branch.active_profile_ids,
            &branch.inactive_profile_predicates,
        )
    };
    if !valid_partition {
        errors.push(format!(
            "branch-catalog branch {} has invalid active/inactive profile partition",
            branch.branch_id
        ));
    }
    if !authenticated_scopes
        && branch.kind != "cfg"
        && !branch.inactive_profile_predicates.is_empty()
    {
        errors.push(format!(
            "branch-catalog non-cfg branch {} has inactive profile predicates",
            branch.branch_id
        ));
    }
}

fn validate_branch_span(branch: &BranchRecord, errors: &mut Vec<String>) {
    if is_placeholder(branch.source_excerpt_sha256.as_str())
        || branch.span.start_line == 0
        || branch.span.end_line == 0
        || branch.span.end_line < branch.span.start_line
    {
        errors.push(format!(
            "branch-catalog branch {} has placeholder or invalid span",
            branch.branch_id
        ));
    }
}

fn validate_branch_outcomes(
    branch: &BranchRecord,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for outcome in &branch.outcomes {
        if let Some(leaf_id) = outcome.strip_prefix("leaf:")
            && !leaf_ids.contains(leaf_id)
        {
            errors.push(format!(
                "branch-catalog branch {} references unknown leaf outcome {}",
                branch.branch_id, leaf_id
            ));
        }
    }
}
