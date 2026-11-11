use super::*;

#[test]
fn token_formatting_links_operational_cfg_to_ast_branch_without_changing_spans() -> TestResult {
    let source = "#[cfg(\n    target_os  =  \"macos\"\n)]\nfn gated() {}";
    let (state, _discovered, root) = scan_source_fixture(
        "branch-cfg-token-identity",
        &[("src/lib.rs", source)],
        "src/lib.rs",
    )?;
    let captured = scan_cfg_edges(
        source,
        &["target_os=\"macos\"".to_string()].into_iter().collect(),
    )?;
    let profiles = profiles_with_captured_cfg_edges(&captured);
    let catalog = string_result(
        crate::source_closure::branch_catalog::materialize_branch_catalog(
            test_manifest_root(),
            &state,
            &profiles,
            &root,
        ),
    )?;
    let cfg_branch = catalog
        .branches
        .iter()
        .find(|branch| branch.kind == "cfg")
        .ok_or_else(|| test_error("cfg branch missing"))?;

    assert_token_formatting_branch(cfg_branch, &captured);
    cleanup_dir(root)?;
    Ok(())
}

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

fn profiles_with_captured_cfg_edges(
    captured: &[crate::source_closure::operational_cfg::CfgEdgeRecord],
) -> Vec<crate::source_closure::profile_model::ProfileRecord> {
    let mut profiles = test_profiles();
    for profile in &mut profiles {
        if profile.id != "macos-latest" {
            profile.inactive_cfg_edges = captured
                .iter()
                .map(
                    |edge| crate::source_closure::operational_input::InactiveCfgEdge {
                        edge_id: edge.id.clone(),
                        predicate: edge.predicate.clone(),
                        span: edge.span.clone(),
                    },
                )
                .collect();
        }
    }
    profiles
}

fn assert_token_formatting_branch(
    cfg_branch: &crate::source_closure::artifact_model::BranchRecord,
    captured: &[crate::source_closure::operational_cfg::CfgEdgeRecord],
) {
    assert_eq!(cfg_branch.condition, captured[0].predicate);
    assert_eq!(captured[0].span, "src/lib.rs:1:3");
    assert_eq!(cfg_branch.span.start_line, 1);
    assert_eq!(cfg_branch.span.end_line, 3);
    assert_eq!(cfg_branch.active_profile_ids, ["macos-latest"]);
    assert_eq!(cfg_branch.inactive_profile_predicates.len(), 2);
}
