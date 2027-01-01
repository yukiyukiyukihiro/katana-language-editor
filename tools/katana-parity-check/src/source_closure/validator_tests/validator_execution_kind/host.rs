use std::collections::BTreeSet;

use super::{ExecutionRecordArtifact, LeafManifestArtifact, execution_coverage, fixture};

#[test]
fn host_coverage_requires_exact_leaf_profile_pairs() -> Result<(), String> {
    let (mut executions, manifest) = fixture()?;
    let leaf_ids = manifest
        .leafs
        .iter()
        .map(|leaf| leaf.leaf_id.clone())
        .collect::<BTreeSet<_>>();
    let mut errors = Vec::new();
    execution_coverage::validate_full(&executions, &manifest, &leaf_ids, &mut errors);
    assert!(errors.is_empty(), "valid set rejected: {errors:?}");

    assert_host_duplicate_rejected(&mut executions, &manifest, &leaf_ids)?;
    assert_host_surplus_rejected(
        &mut executions,
        &manifest,
        &leaf_ids,
        "surplus-host-leaf",
        true,
    )?;
    assert_host_surplus_rejected(
        &mut executions,
        &manifest,
        &leaf_ids,
        "surplus-host-profile",
        false,
    )?;
    Ok(())
}

fn assert_host_duplicate_rejected(
    executions: &mut ExecutionRecordArtifact,
    manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
) -> Result<(), String> {
    let mut duplicate = executions
        .executions
        .first()
        .cloned()
        .ok_or("fixture has no execution")?;
    duplicate.execution_id.push_str("-duplicate-id");
    executions.executions.push(duplicate);
    let mut errors = Vec::new();
    execution_coverage::validate_full(executions, manifest, leaf_ids, &mut errors);
    assert!(
        errors
            .iter()
            .any(|error| error.contains("KatanaHost") && error.contains("exactly once"))
    );
    executions.executions.pop();
    Ok(())
}

fn assert_host_surplus_rejected(
    executions: &mut ExecutionRecordArtifact,
    manifest: &LeafManifestArtifact,
    leaf_ids: &BTreeSet<String>,
    value: &str,
    is_leaf: bool,
) -> Result<(), String> {
    let mut surplus = executions
        .executions
        .first()
        .cloned()
        .ok_or("fixture has no execution")?;
    if is_leaf {
        surplus.leaf_id = value.to_string();
    } else {
        surplus.execution_profile_id = value.to_string();
    }
    executions.executions.push(surplus);
    let mut errors = Vec::new();
    execution_coverage::validate_full(executions, manifest, leaf_ids, &mut errors);
    assert!(
        errors
            .iter()
            .any(|error| error.contains("KatanaHost") && error.contains(value))
    );
    executions.executions.pop();
    Ok(())
}
