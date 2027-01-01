use super::{RequirementSourceInventoryReport, SourceClosureArtifact, SourceClosureFile, source};
use crate::source_closure::fixed_reference::SdkSourceRoot;
use crate::source_closure::source_requirement_alias_ledger::RequirementSourceAliasLedger;
use crate::source_closure::source_requirements_ledger::SourceRequirementsLedger;

const ID: &str = "document.tab-operation-family";
const REQUIREMENTS: &[u8] = include_bytes!("../../../../../docs/v0-1-0-editor-requirements.md");
const TAB_OPERATION_DIRECTORY: &str = "crates/katana-ui/src/views/top_bar/tab_bar";
const TAB_ITEM_DIRECTORY: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_item";
const TAB_OPERATION_DIRECT_FILES: [&str; 10] = [
    "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/group_header_popup.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/items.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/mod.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/nav.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/strip_renderer.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_context_menu.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_ghost.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_item_tests.rs",
];
const TAB_OPERATION_HANDLER_FILES: [&str; 10] = [
    "crates/katana-ui/src/app/action/process_tabs.rs",
    "crates/katana-ui/src/app/action/process_document.rs",
    "crates/katana-ui/src/app/action/process_groups.rs",
    "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
    "crates/katana-ui/src/app/action/process_reorder.rs",
    "crates/katana-ui/src/app/workspace/open/session.rs",
    "crates/katana-ui/src/app/doc_close.rs",
    "crates/katana-ui/src/views/panels/tree/ui.rs",
    "crates/katana-ui/src/views/panels/tree/tab_group_menu.rs",
    "crates/katana-core/src/workspace/mod.rs",
];

fn sdk_source(sdk: &SdkSourceRoot, paths: &[String]) -> Result<SourceClosureArtifact, String> {
    let mut artifact = source(&[]);
    for path in paths {
        artifact.files.push(SourceClosureFile {
            path: path.clone(),
            sha256: crate::source_closure::fingerprint::sha256_hex(&sdk.read(path)?),
            incoming_edges: vec![],
            classification: "source".to_string(),
            classification_rationale: "SDK-authenticated regression fixture".to_string(),
        });
    }
    Ok(artifact)
}

fn report(
    paths: &[String],
    sdk: &SdkSourceRoot,
) -> Result<RequirementSourceInventoryReport, String> {
    RequirementSourceInventoryReport::build(
        REQUIREMENTS,
        &sdk_source(sdk, paths)?,
        &RequirementSourceAliasLedger::verified_alias_entries()?,
    )
}

fn paths(sdk: &SdkSourceRoot) -> Result<Vec<String>, String> {
    let text = std::str::from_utf8(REQUIREMENTS).map_err(|error| error.to_string())?;
    let row = RequirementSourceAliasLedger::requirement_source_rows(text)?
        .into_iter()
        .find(|row| row.requirement_id == ID)
        .ok_or("tab operation requirement is missing")?;
    let mut paths = SourceRequirementsLedger::normalized_source_paths(&row.source_cell)
        .into_iter()
        .collect::<Vec<_>>();
    paths.extend(TAB_OPERATION_DIRECT_FILES.iter().map(ToString::to_string));
    paths.extend(sdk.directory_paths(TAB_ITEM_DIRECTORY)?);
    paths.extend(TAB_OPERATION_HANDLER_FILES.iter().map(ToString::to_string));
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn unresolved(report: &RequirementSourceInventoryReport) -> Result<&[String], String> {
    report
        .rows
        .iter()
        .find(|row| row.requirement_id == ID)
        .map(|row| row.unresolved.as_slice())
        .ok_or_else(|| "tab operation inventory row is missing".to_string())
}

#[test]
fn authenticated_tab_operation_sources_are_inventoried() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let paths = paths(&sdk)?;
    let report = report(&paths, &sdk)?;
    let row = report
        .rows
        .iter()
        .find(|row| row.requirement_id == ID)
        .ok_or("tab operation inventory row is missing")?;
    assert_eq!(
        row.unresolved,
        [format!(
            "unclassified semantic reference: {}",
            row.source_cell
        )]
    );
    for path in paths {
        assert!(
            report
                .entries
                .iter()
                .any(|entry| { entry.requirement_id == ID && entry.source_path == path }),
            "missing tab operation source {path}"
        );
    }
    Ok(())
}

#[test]
fn authenticated_tab_operation_omissions_remain_unresolved() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    let paths = paths(&sdk)?;
    let handler = TAB_OPERATION_HANDLER_FILES[1];
    let without_handler = paths
        .iter()
        .filter(|path| path.as_str() != handler)
        .cloned()
        .collect::<Vec<_>>();
    assert!(
        unresolved(&report(&without_handler, &sdk)?)?
            .contains(&format!("unscanned source: {handler}"))
    );
    let prefix = format!("{TAB_OPERATION_DIRECTORY}/");
    let without_directory = paths
        .into_iter()
        .filter(|path| !path.starts_with(&prefix))
        .collect::<Vec<_>>();
    assert!(
        unresolved(&report(&without_directory, &sdk)?)?
            .contains(&format!("unexpanded directory: {prefix}**"))
    );
    Ok(())
}
