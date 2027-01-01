#[path = "source_roots_group_contract_tests_support.rs"]
mod support;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use support::*;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

use super::super::ast_scan::SourceClosureVisitor;
use super::super::fixed_reference::SdkSourceRoot;
use super::super::scan_state::ScanState;
use super::super::source_requirement_alias_ledger::RequirementSourceAliasLedger;
use super::super::source_requirements_ledger::SourceRequirementsLedger;
use super::super::source_roots_ledger::validate_documented_paths;

const SOURCE_UNIVERSE: &str =
    include_str!("../../../../docs/v0-1-0-katana-editor-source-universe.md");
const ROOT_MANIFEST: &str = include_str!("../../../../docs/v0-1-0-source-closure-roots.json");
const REQUIREMENTS: &str = include_str!("../../../../docs/v0-1-0-editor-requirements.md");
const TAB_GROUP_SOURCE_PATHS: [&str; 8] = [
    "crates/katana-ui/src/app/action/process_groups.rs",
    "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
    "crates/katana-ui/src/app/action/process_reorder.rs",
    "crates/katana-ui/src/views/top_bar/tab_drag.rs",
    "crates/katana-ui/src/views/top_bar/types.rs",
    "crates/katana-ui/src/views/top_bar/logic.rs",
    "crates/katana-ui/src/views/top_bar/tab_border.rs",
    "crates/katana-ui/src/views/top_bar/tab_drop_indicator.rs",
];
const TREE_GROUP_ORIGIN_SOURCE_PATHS: [&str; 2] = [
    "crates/katana-ui/src/views/panels/tree/ui.rs",
    "crates/katana-ui/src/views/panels/tree/tab_group_menu.rs",
];
const TAB_GROUP_MENU_SOURCE_PATH: &str = "crates/katana-ui/src/views/panels/tree/tab_group_menu.rs";
const TAB_OPERATION_DIRECTORY_ROOT: &str = "crates/katana-ui/src/views/top_bar/tab_bar";
const TAB_OPERATION_HANDLER_PATHS: [&str; 5] = [
    "crates/katana-ui/src/app/action/process_document.rs",
    "crates/katana-ui/src/app/action/process_groups.rs",
    "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
    "crates/katana-ui/src/app/action/process_reorder.rs",
    "crates/katana-ui/src/app/workspace/open/session.rs",
];

#[test]
fn tab_operation_requirement_parses_exact_directory_and_source_files() -> Result<(), String> {
    let rows = RequirementSourceAliasLedger::requirement_source_rows(REQUIREMENTS)?;
    let row = rows
        .iter()
        .find(|row| row.requirement_id == "document.tab-operation-family")
        .ok_or("tab-operation requirement is missing")?;
    let roots = SourceRequirementsLedger::normalized_directory_prefixes(&row.source_cell);
    assert!(
        roots.contains(TAB_OPERATION_DIRECTORY_ROOT),
        "tab-operation omits tab-bar directory"
    );
    let paths = SourceRequirementsLedger::normalized_source_paths(&row.source_cell);
    for path in TREE_GROUP_ORIGIN_SOURCE_PATHS
        .into_iter()
        .chain(TAB_OPERATION_HANDLER_PATHS)
    {
        assert!(
            paths.contains(path),
            "tab-operation requirement omits {path}"
        );
    }
    Ok(())
}

#[test]
fn tab_group_sources_are_exact_documented_roots_and_sdk_authenticated()
-> Result<(), Box<dyn std::error::Error>> {
    assert_sources_are_documented_and_sdk_authenticated(&TAB_GROUP_SOURCE_PATHS, None)
}

#[test]
fn each_tab_group_source_omission_is_rejected_with_real_fixture_files()
-> Result<(), Box<dyn std::error::Error>> {
    assert_each_source_omission_is_rejected(&TAB_GROUP_SOURCE_PATHS)
}

#[test]
fn tree_group_origin_sources_are_host_owned_and_sdk_authenticated()
-> Result<(), Box<dyn std::error::Error>> {
    assert_sources_are_documented_and_sdk_authenticated(
        &TREE_GROUP_ORIGIN_SOURCE_PATHS,
        Some("workspace tree group action origin"),
    )
}

#[test]
fn each_tree_group_origin_source_omission_is_rejected_with_real_fixture_files()
-> Result<(), Box<dyn std::error::Error>> {
    assert_each_source_omission_is_rejected(&TREE_GROUP_ORIGIN_SOURCE_PATHS)
}

#[test]
fn tab_group_menu_action_candidates_keep_exact_variant_source_and_line_identity()
-> Result<(), Box<dyn std::error::Error>> {
    let state = scan_tab_group_menu()?;
    assert_tab_group_menu_actions(&state)
}
