use super::*;
use crate::source_closure::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, BranchRecord, LeafStatusRecord,
};

#[test]
fn source_cfg_one_active_profile_is_accepted_and_invalid_requirements_rejected() -> TestResult {
    check_source_partition("true", &["macos-latest"])
}

#[test]
fn source_cfg_two_active_profiles_are_accepted_and_invalid_requirements_rejected() -> TestResult {
    check_source_partition("false", &["macos-latest", "ubuntu-latest"])
}

fn check_source_partition(condition: &str, expected: &[&str]) -> TestResult {
    let (state, _discovered, root) = scan_source_fixture(
        &format!("leaf-required-source-partition-{condition}"),
        &[("src/lib.rs", NESTED_CFG_SOURCE)],
        "src/lib.rs",
    )?;
    let result = check_catalog_partition(&state, &root, condition, expected);
    cleanup_dir(root)?;
    result
}

fn check_catalog_partition(
    state: &crate::source_closure::scan_state::ScanState,
    root: &std::path::Path,
    condition: &str,
    expected: &[&str],
) -> TestResult {
    let catalog = source_catalog(state, root)?;
    let branch = branch_with_condition(&catalog, "if", condition, "cfg-derived if missing")?;
    assert_source_profiles(branch, expected);
    let (mut leaf, actions) = linked_legacy_fixture(&catalog, branch);
    assert_positive_entry(&leaf, &actions, &catalog);
    assert_invalid_requirements(&mut leaf, &actions, &catalog);
    Ok(())
}

fn source_catalog(
    state: &crate::source_closure::scan_state::ScanState,
    root: &std::path::Path,
) -> TestResult<BranchCatalogArtifact> {
    let profiles = nested_cfg_profiles(NESTED_CFG_SOURCE)?;
    let catalog = string_result(
        crate::source_closure::branch_catalog::materialize_branch_catalog(
            test_manifest_root(),
            state,
            &profiles,
            root,
        ),
    )?;
    assert_nested_cfg_profiles(&catalog)?;
    Ok(catalog)
}

fn assert_source_profiles(branch: &BranchRecord, expected: &[&str]) {
    let expected_ids = expected
        .iter()
        .map(|id| (*id).to_string())
        .collect::<Vec<_>>();
    assert_eq!(branch.active_profile_ids, expected_ids);
    assert!(!branch.inactive_profile_predicates.is_empty());
}

fn linked_legacy_fixture(
    catalog: &BranchCatalogArtifact,
    branch: &BranchRecord,
) -> (LeafStatusRecord, ActionOriginsArtifact) {
    let (mut leaf, actions) =
        crate::source_closure::validator::profile_partition_fixture(catalog.root.clone());
    assert_legacy_action_fixture(&leaf, &actions);
    leaf.source_branches = vec![branch.branch_id.clone()];
    leaf.required_profile_ids = branch.active_profile_ids.clone();
    (leaf, actions)
}

fn assert_legacy_action_fixture(leaf: &LeafStatusRecord, actions: &ActionOriginsArtifact) {
    assert_eq!(actions.actions.len(), 1);
    let action = &actions.actions[0];
    assert_eq!(
        leaf.action_origin_ids.as_slice(),
        std::slice::from_ref(&action.action_id)
    );
    let action_profiles = action
        .active_profile_ids
        .iter()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        action_profiles,
        crate::source_closure::model::CANONICAL_PROFILE_IDS
            .into_iter()
            .map(str::to_string)
            .collect()
    );
}

fn assert_positive_entry(
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    catalog: &BranchCatalogArtifact,
) {
    let errors = crate::source_closure::leaf_validation::required_profile_errors_for_test(
        leaf, actions, catalog,
    );
    assert!(
        errors.is_empty(),
        "genuine source partition rejected: {errors:?}"
    );
}

fn invalid_requirements(required: &[String]) -> Vec<(&'static str, Vec<String>, bool)> {
    let mut omitted = required.to_vec();
    omitted.pop();
    let omission_invalid_shape = omitted.is_empty();
    let mut foreign = required.to_vec();
    foreign.push("foreign-profile".into());
    let mut duplicate = required.to_vec();
    duplicate.extend(required.first().cloned());
    vec![
        ("omission", omitted, omission_invalid_shape),
        ("foreign", foreign, true),
        ("duplicate", duplicate, true),
        ("empty", Vec::new(), true),
    ]
}

fn assert_invalid_requirements(
    leaf: &mut LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    catalog: &BranchCatalogArtifact,
) {
    let valid = leaf.required_profile_ids.clone();
    for (label, invalid, invalid_shape) in invalid_requirements(&valid) {
        assert_ne!(invalid, valid, "{label} must change the valid requirements");
        leaf.required_profile_ids = invalid;
        let errors = crate::source_closure::leaf_validation::required_profile_errors_for_test(
            leaf, actions, catalog,
        );
        assert_diagnostic(
            &errors,
            label,
            "required profiles do not match source branch/action partitions",
        );
        if invalid_shape {
            assert_diagnostic(&errors, label, "invalid/missing required profiles");
        }
    }
}

fn assert_diagnostic(errors: &[String], label: &str, diagnostic: &str) {
    assert!(
        errors.iter().any(|error| error.contains(diagnostic)),
        "{label} was not rejected with {diagnostic}: {errors:?}"
    );
}
