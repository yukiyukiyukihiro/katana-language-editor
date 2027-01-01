use std::collections::{BTreeMap, BTreeSet};

use super::model::{
    ExecutionKind, ExecutionRecordArtifact, LeafManifestArtifact, LeafStatusRecord,
};

pub(super) fn validate_kle_boundary(
    executions: &ExecutionRecordArtifact,
    manifest: &LeafManifestArtifact,
    errors: &mut Vec<String>,
) {
    if executions
        .executions
        .iter()
        .any(|record| !matches!(record.execution_kind, ExecutionKind::KucConsumerArtifact))
    {
        errors
            .push("KLE release execution records must contain only KUC consumer artifacts".into());
    }
    validate_kle_profile_coverage(executions, manifest, errors);
}

fn validate_kle_profile_coverage(
    executions: &ExecutionRecordArtifact,
    manifest: &LeafManifestArtifact,
    errors: &mut Vec<String>,
) {
    let expected = expected_leaf_profile_pairs(manifest);
    let actual = count_leaf_profile_pairs(executions, ExecutionKind::KucConsumerArtifact);
    validate_exact_leaf_profile_pairs(
        &expected,
        &actual,
        "KLE consumer executions must cover each leaf/profile exactly once",
        errors,
    );
}

fn expected_leaf_profile_pairs(manifest: &LeafManifestArtifact) -> BTreeSet<(&str, &str)> {
    manifest
        .leafs
        .iter()
        .flat_map(|leaf| {
            leaf.required_profile_ids
                .iter()
                .map(|profile_id| (leaf.leaf_id.as_str(), profile_id.as_str()))
        })
        .collect()
}

pub(super) fn validate_rc_boundary(executions: &ExecutionRecordArtifact, errors: &mut Vec<String>) {
    if !executions.executions.is_empty() {
        errors.push(
            "RC source-closure artifacts must not claim KatanA host execution before #336 adoption"
                .to_string(),
        );
    }
}

pub(super) fn validate_full(
    executions: &ExecutionRecordArtifact,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let expected = expected_leaf_profile_pairs(leaf_manifest);
    let actual = count_leaf_profile_pairs(executions, ExecutionKind::KatanaHost);
    validate_exact_leaf_profile_pairs(
        &expected,
        &actual,
        "KatanaHost executions must cover each leaf/profile exactly once",
        errors,
    );
    validate_required_host_coverage(&actual, leaf_manifest, leaf_ids, executions, errors);
}

fn validate_required_host_coverage(
    actual: &BTreeMap<(&str, &str), usize>,
    leaf_manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    executions: &ExecutionRecordArtifact,
    errors: &mut Vec<String>,
) {
    let covered_leaf_ids = actual
        .keys()
        .map(|(leaf_id, _)| *leaf_id)
        .collect::<BTreeSet<_>>();
    for leaf_id in leaf_ids {
        if !covered_leaf_ids.contains(leaf_id.as_str()) {
            errors.push(format!(
                "execution-record is missing required leaf execution: {leaf_id}"
            ));
        }
    }
    let declared_executions = executions
        .executions
        .iter()
        .filter(|execution| matches!(execution.execution_kind, ExecutionKind::KatanaHost))
        .map(|execution| (execution.leaf_id.as_str(), execution.execution_id.as_str()))
        .collect::<BTreeSet<_>>();
    for leaf in &leaf_manifest.leafs {
        validate_declared_execution(&declared_executions, leaf, errors);
        validate_leaf_profiles(actual, leaf, errors);
    }
}

fn count_leaf_profile_pairs(
    executions: &ExecutionRecordArtifact,
    execution_kind: ExecutionKind,
) -> BTreeMap<(&str, &str), usize> {
    let mut counts = BTreeMap::new();
    for record in &executions.executions {
        if matches!(
            (&record.execution_kind, &execution_kind),
            (
                ExecutionKind::KucConsumerArtifact,
                ExecutionKind::KucConsumerArtifact
            ) | (ExecutionKind::KatanaHost, ExecutionKind::KatanaHost)
        ) {
            *counts
                .entry((
                    record.leaf_id.as_str(),
                    record.execution_profile_id.as_str(),
                ))
                .or_default() += 1;
        }
    }
    counts
}

fn validate_exact_leaf_profile_pairs(
    expected: &BTreeSet<(&str, &str)>,
    actual: &BTreeMap<(&str, &str), usize>,
    diagnostic: &str,
    errors: &mut Vec<String>,
) {
    for (leaf_id, profile_id) in expected
        .iter()
        .chain(actual.keys())
        .copied()
        .collect::<BTreeSet<_>>()
    {
        if actual.get(&(leaf_id, profile_id)).copied() != Some(1)
            || !expected.contains(&(leaf_id, profile_id))
        {
            errors.push(format!("{diagnostic}: {leaf_id}/{profile_id}"));
        }
    }
}

fn validate_declared_execution(
    declared_executions: &BTreeSet<(&str, &str)>,
    leaf: &LeafStatusRecord,
    errors: &mut Vec<String>,
) {
    if !leaf.execution_id.as_deref().is_some_and(|execution_id| {
        declared_executions.contains(&(leaf.leaf_id.as_str(), execution_id))
    }) {
        errors.push(format!(
            "execution-record is missing declared execution {:?} for leaf {}",
            leaf.execution_id, leaf.leaf_id
        ));
    }
}

fn validate_leaf_profiles(
    covered_pairs: &BTreeMap<(&str, &str), usize>,
    leaf: &LeafStatusRecord,
    errors: &mut Vec<String>,
) {
    for profile_id in &leaf.required_profile_ids {
        if !covered_pairs.contains_key(&(leaf.leaf_id.as_str(), profile_id.as_str())) {
            errors.push(format!(
                "execution-record is missing required profile {profile_id} for leaf {}",
                leaf.leaf_id
            ));
        }
    }
}
