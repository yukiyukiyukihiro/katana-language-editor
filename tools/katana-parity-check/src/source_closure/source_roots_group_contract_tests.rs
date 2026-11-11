use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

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

fn scan_tab_group_menu() -> Result<ScanState, Box<dyn std::error::Error>> {
    let sdk = SdkSourceRoot::open_default()?;
    let source = sdk.read(TAB_GROUP_MENU_SOURCE_PATH)?;
    let source_text = std::str::from_utf8(&source)?;
    let file = syn::parse_file(source_text)?;
    let current_path = Path::new(TAB_GROUP_MENU_SOURCE_PATH);
    let mut state = ScanState::default();
    let mut discovered = Vec::new();

    SourceClosureVisitor::new(
        Path::new("."),
        current_path,
        TAB_GROUP_MENU_SOURCE_PATH,
        &mut state,
        &mut discovered,
    )
    .scan_file(&file);
    Ok(state)
}

fn assert_tab_group_menu_actions(state: &ScanState) -> Result<(), Box<dyn std::error::Error>> {
    assert_tab_group_candidate_count(state);
    const EXPECTED: &[(&str, &str, usize)] = &[
        ("CreateTabGroupMany", "impl::handle_create_group_click", 55),
        ("CreateTabGroup", "impl::handle_create_group_click", 63),
        ("AddTabsToGroup", "impl::handle_add_to_group_click", 85),
        ("AddTabToGroup", "impl::handle_add_to_group_click", 92),
    ];
    for &(variant, symbol, line) in EXPECTED {
        let candidate = state
            .action_constructions
            .iter()
            .find(|candidate| candidate.variant.as_deref() == Some(variant))
            .ok_or_else(|| format!("missing action candidate {variant}"))?;
        assert_eq!(candidate.file, TAB_GROUP_MENU_SOURCE_PATH);
        assert_eq!(candidate.symbol, symbol);
        assert!(
            candidate
                .span
                .starts_with(&format!("katana:{TAB_GROUP_MENU_SOURCE_PATH}:{line}:")),
            "candidate {variant} has unexpected span {}",
            candidate.span
        );
    }
    Ok(())
}

fn assert_tab_group_candidate_count(state: &ScanState) {
    let candidates = state
        .action_constructions
        .iter()
        .map(|candidate| {
            (
                candidate.file.as_str(),
                candidate.variant.as_deref(),
                candidate.symbol.as_str(),
                candidate.span.as_str(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        candidates.len(),
        4,
        "unexpected action candidate set: {candidates:?}"
    );
}

fn assert_sources_are_documented_and_sdk_authenticated(
    paths: &[&str],
    requirement_marker: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let roots = manifest["file_roots"]
        .as_array()
        .ok_or("source-root manifest file_roots is missing")?;
    let sdk = SdkSourceRoot::open_default()?;

    if let Some(marker) = requirement_marker {
        assert!(REQUIREMENTS.contains(marker));
    }
    for &path in paths {
        assert!(REQUIREMENTS.contains(path), "requirements omit {path}");
        assert!(
            SOURCE_UNIVERSE.contains(path),
            "source universe omits {path}"
        );
        assert!(
            roots.iter().any(|root| root.as_str() == Some(path)),
            "file_roots omits exact path {path}"
        );
        let bytes = sdk.read(path)?;
        syn::parse_file(std::str::from_utf8(&bytes)?)?;
    }
    Ok(())
}

fn assert_each_source_omission_is_rejected(
    paths: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    let fixture = FixtureBuilder::root()?;
    let resolved = paths
        .iter()
        .copied()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    write_group_handler_fixtures(fixture.path(), &resolved)?;
    validate_documented_paths(SOURCE_UNIVERSE.as_bytes(), fixture.path(), &resolved)?;

    for missing in &resolved {
        let mut incomplete = resolved.clone();
        assert!(incomplete.remove(missing));
        assert!(
            matches!(
                validate_documented_paths(
                    SOURCE_UNIVERSE.as_bytes(), fixture.path(), &incomplete
                ),
                Err(error) if error.contains(missing)
            ),
            "validator did not identify omitted path {missing}"
        );
    }
    Ok(())
}

fn write_group_handler_fixtures(
    root: &std::path::Path,
    paths: &BTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    for path in paths {
        let file = root.join(path);
        fs::create_dir_all(file.parent().ok_or("group source has no parent")?)?;
        fs::write(&file, "pub struct GroupHandlerFixture;\n")?;
        assert!(file.is_file(), "fixture source is not a file: {path}");
    }
    Ok(())
}
