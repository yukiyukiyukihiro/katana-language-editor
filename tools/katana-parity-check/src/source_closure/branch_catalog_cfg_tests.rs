use super::*;

const NESTED_CFG_SOURCE: &str = "#[cfg(unix)] mod outer { #[cfg(target_os = \"macos\")] fn gated() { if true {} match Some(1) { Some(_) => {}, None => {} } } fn sibling() { if false {} } }";

fn scan_cfg_edges(
    source: &str,
    predicates: &std::collections::BTreeSet<String>,
) -> Result<Vec<crate::source_closure::operational_cfg::CfgEdgeRecord>, String> {
    crate::source_closure::operational_cfg::scan_cfg_edges(
        "src/lib.rs",
        source.as_bytes(),
        predicates,
    )
}

#[test]
fn production_catalog_inherits_nested_cfg_guards_without_sibling_leakage() -> TestResult {
    let source = NESTED_CFG_SOURCE;
    let (state, _discovered, root) = scan_source_fixture(
        "branch-cfg-scope-production",
        &[("src/lib.rs", source)],
        "src/lib.rs",
    )?;

    let profiles = nested_cfg_profiles(source)?;

    let catalog = string_result(
        crate::source_closure::branch_catalog::materialize_branch_catalog(
            test_manifest_root(),
            &state,
            &profiles,
            &root,
        ),
    )?;
    assert_nested_cfg_profiles(&catalog)?;
    cleanup_dir(root)?;
    Ok(())
}

fn nested_cfg_profiles(
    source: &str,
) -> TestResult<Vec<crate::source_closure::profile_model::ProfileRecord>> {
    let mut profiles = test_profiles();
    for profile in &mut profiles {
        let cfg_values = cfg_values_for_profile(&profile.id)?;
        profile.inactive_cfg_edges = scan_cfg_edges(source, &cfg_values)?
            .into_iter()
            .filter(|edge| !edge.active)
            .map(
                |edge| crate::source_closure::operational_input::InactiveCfgEdge {
                    edge_id: edge.id,
                    predicate: edge.predicate,
                    span: edge.span,
                },
            )
            .collect();
    }
    Ok(profiles)
}

fn cfg_values_for_profile(profile_id: &str) -> TestResult<std::collections::BTreeSet<String>> {
    let values = match profile_id {
        "macos-latest" => ["target_os=\"macos\"", "unix"],
        "windows-latest" => ["target_os=\"windows\"", "windows"],
        "ubuntu-latest" => ["target_os=\"linux\"", "unix"],
        _ => return Err(test_error(format!("unexpected profile {profile_id}"))),
    };
    Ok(values.into_iter().map(str::to_string).collect())
}

fn assert_nested_cfg_profiles(
    catalog: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> TestResult<()> {
    let nested_if = branch_with_condition(catalog, "if", "true", "nested if branch missing")?;
    let sibling_if = branch_with_condition(catalog, "if", "false", "sibling if branch missing")?;
    let nested_match =
        branch_with_condition(catalog, "match", "Some(_)", "nested match branch missing")?;
    assert_nested_cfg_profile_ids(nested_if, sibling_if, nested_match);
    assert_catalog_keeps_all_branches_unclassified(catalog);
    Ok(())
}

fn branch_with_condition<'a>(
    catalog: &'a crate::source_closure::artifact_model::BranchCatalogArtifact,
    kind: &str,
    condition: &str,
    error: &str,
) -> TestResult<&'a crate::source_closure::artifact_model::BranchRecord> {
    catalog
        .branches
        .iter()
        .find(|branch| branch.kind == kind && branch.condition == condition)
        .ok_or_else(|| test_error(error))
}

fn assert_nested_cfg_profile_ids(
    nested_if: &crate::source_closure::artifact_model::BranchRecord,
    sibling_if: &crate::source_closure::artifact_model::BranchRecord,
    nested_match: &crate::source_closure::artifact_model::BranchRecord,
) {
    let nested_inactive = ["ubuntu-latest".to_string(), "windows-latest".to_string()].into();
    let sibling_inactive = ["windows-latest".to_string()].into();
    assert_eq!(nested_if.inactive_profile_predicates.len(), 3);
    assert_eq!(nested_match.inactive_profile_predicates.len(), 3);
    assert_eq!(inactive_profile_ids(nested_if), nested_inactive);
    assert_eq!(inactive_profile_ids(nested_match), nested_inactive);
    assert_eq!(inactive_profile_ids(sibling_if), sibling_inactive);
    assert_eq!(nested_if.active_profile_ids, ["macos-latest"]);
    assert_eq!(
        sibling_if.active_profile_ids,
        ["macos-latest", "ubuntu-latest"]
    );
}

fn inactive_profile_ids(
    branch: &crate::source_closure::artifact_model::BranchRecord,
) -> std::collections::BTreeSet<String> {
    branch
        .inactive_profile_predicates
        .iter()
        .map(|predicate| predicate.profile_id.clone())
        .collect()
}

fn assert_catalog_keeps_all_branches_unclassified(
    catalog: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) {
    assert_eq!(
        catalog.unclassified_branch_ids.len(),
        catalog.branches.len(),
        "production materialization must retain every branch as unclassified"
    );
    assert!(catalog.branches.iter().all(|branch| {
        catalog.unclassified_branch_ids.contains(&branch.branch_id) && branch.outcomes.is_empty()
    }));
}

#[path = "branch_catalog_cfg_tests/source_derived_profile_tests.rs"]
mod source_derived_profile_tests;

#[path = "branch_catalog_cfg_tests/token_formatting_tests.rs"]
mod token_formatting_tests;
