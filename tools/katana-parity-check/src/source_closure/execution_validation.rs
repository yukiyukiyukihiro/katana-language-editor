use std::collections::BTreeSet;

use super::artifact_validator::ArtifactValidationMode;
use super::execution_coverage;
use super::model::{ExecutionRecordArtifact, LeafManifestArtifact, StorybookArtifacts};
use super::validator_helpers::{
    duplicates, is_canonical_profile_set, is_placeholder, is_terminal_status,
};

#[path = "storybook_record_validation.rs"]
mod storybook_record_validation;

pub(super) fn validate(
    executions: &ExecutionRecordArtifact,
    storybook: &StorybookArtifacts,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) {
    validate_execution_records(executions, leaf_manifest, leaf_ids, mode, errors);
    storybook_record_validation::validate_storybook_records(
        storybook,
        leaf_manifest,
        leaf_ids,
        errors,
    );
}

fn validate_execution_records(
    executions: &ExecutionRecordArtifact,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) {
    validate_execution_header(executions, mode, errors);
    for execution in &executions.executions {
        validate_execution(execution, leaf_ids, errors);
    }
    match mode {
        ArtifactValidationMode::Rc => execution_coverage::validate_rc_boundary(executions, errors),
        ArtifactValidationMode::KleRelease => {
            execution_coverage::validate_kle_boundary(executions, leaf_manifest, errors)
        }
        ArtifactValidationMode::Full => {
            execution_coverage::validate_full(executions, leaf_manifest, leaf_ids, errors)
        }
    }
}

fn validate_execution_header(
    executions: &ExecutionRecordArtifact,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) {
    if !executions.stale_or_missing_leafs.is_empty() {
        errors.push(format!(
            "execution-record has stale or missing leaves: {:?}",
            executions.stale_or_missing_leafs
        ));
    }
    if duplicates(
        executions
            .executions
            .iter()
            .map(|execution| &execution.execution_id),
    ) {
        errors.push("execution-record has duplicate execution ids".to_string());
    }
    if mode == ArtifactValidationMode::Full && executions.executions.is_empty() {
        errors.push("execution-record has no execution entries".to_string());
    }
}

fn validate_execution(
    execution: &super::execution_record_model::ExecutionRecord,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    validate_execution_fields(execution, errors);
    if !is_canonical_profile_set(&execution.execution_profile_id) {
        errors.push(format!(
            "execution-record execution {} has invalid profile",
            execution.execution_id
        ));
    }
    if !leaf_ids.contains(&execution.leaf_id) {
        errors.push(format!(
            "execution-record references unknown leaf {}",
            execution.leaf_id
        ));
    }
}

fn validate_execution_fields(
    execution: &super::execution_record_model::ExecutionRecord,
    errors: &mut Vec<String>,
) {
    if execution.execution_id.trim().is_empty()
        || is_placeholder(&execution.execution_id)
        || is_placeholder(&execution.leaf_id)
        || is_placeholder(&execution.action_route_signature)
        || is_placeholder(&execution.status)
        || execution.status.trim().is_empty()
        || !is_terminal_status(&execution.status)
    {
        errors.push(format!(
            "execution-record execution {} has placeholder or invalid fields",
            execution.execution_id
        ));
    }
}
