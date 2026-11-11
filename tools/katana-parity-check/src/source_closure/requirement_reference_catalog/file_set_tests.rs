use std::collections::BTreeSet;

use super::super::{
    model::{SelectionOutcome, SemanticUnresolved},
    row_selection,
    sources::{AuthenticatedFile, SourceIndex},
};
use super::sdk_fixture::Fixture;

const QUERY: &str = "app_frame/{ui,tab_toolbar}.rs";
const PATHS: [&str; 2] = [
    "crates/katana-ui/src/views/app_frame/ui.rs",
    "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
];

#[test]
fn brace_reference_requires_every_member_in_the_authenticated_index() -> Result<(), String> {
    let mut sources = SourceIndex::new();
    sources.insert(PATHS[0].into(), test_file());
    let rows = row_selection::collect(&[], &sources)?;
    let item = tab_reference(&rows)?;
    assert!(item.files.is_empty());
    assert_eq!(item.selection, SelectionOutcome::Unsupported);
    assert_eq!(item.unresolved, [SemanticUnresolved::PathNotAuthenticated]);
    Ok(())
}

#[test]
fn fixed_tab_reference_preserves_source_order_and_checksums() -> Result<(), String> {
    let fixture = Fixture::load_with_paths(&PATHS)?;
    let item = tab_reference(&fixture.catalog.rows)?;
    assert_eq!(item.selection, SelectionOutcome::FileSet);
    assert!(item.file.is_none() && item.candidates.is_empty());
    assert_eq!(item.unresolved, [SemanticUnresolved::ExecutionEffect]);
    assert_eq!(
        item.files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        PATHS
    );
    for file in &item.files {
        let bytes = fixture.sdk.read(&file.path)?;
        assert_eq!(
            file.sha256,
            crate::source_closure::fingerprint::sha256_hex(&bytes)
        );
    }
    fixture.validate(&super::super::generation::canonical(&fixture.catalog)?)
}

fn tab_reference(
    rows: &[super::super::model::RequirementRow],
) -> Result<&super::super::model::Occurrence, String> {
    rows.iter()
        .find(|row| row.requirement_id == "document.tab-operation-family")
        .and_then(|row| {
            row.occurrences
                .iter()
                .find(|occurrence| occurrence.content == QUERY)
        })
        .ok_or("missing tab operation brace reference".into())
}

fn test_file() -> AuthenticatedFile {
    AuthenticatedFile {
        source_utf8: String::new(),
        sha256: "test".into(),
        declarations: Vec::new(),
    }
}

pub(super) fn assert_braced_app_sources(
    fixture: &Fixture,
    item: &super::super::model::Occurrence,
) -> Result<(), String> {
    let expected = crate::source_closure::source_requirements_ledger::SourceRequirementsLedger::normalized_source_paths(&item.content);
    let actual = item
        .files
        .iter()
        .map(|file| file.path.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(actual, expected);
    assert!(!actual.is_empty());
    for file in &item.files {
        assert!(
            fixture
                .closure
                .files
                .iter()
                .any(|entry| { entry.path == file.path && entry.sha256 == file.sha256 })
        );
    }
    Ok(())
}

#[test]
fn fixed_scroll_file_group_requires_and_preserves_both_authentic_members() -> Result<(), String> {
    const PATHS: [&str; 2] = [
        "crates/katana-ui/src/state/scroll.rs",
        "crates/katana-ui/src/state/scroll_sync/mod.rs",
    ];
    let fixture = Fixture::load_with_paths(&PATHS)?;
    let reference = scroll_reference(&fixture.catalog.rows)?;
    assert_eq!(reference.selection, SelectionOutcome::FileSet);
    assert_eq!(reference.unresolved, [SemanticUnresolved::ExecutionEffect]);
    assert_eq!(
        reference
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        PATHS
    );
    fixture.validate(&super::super::generation::canonical(&fixture.catalog)?)?;
    let missing_member = Fixture::load_with_paths(&PATHS[..1])?;
    let incomplete = scroll_reference(&missing_member.catalog.rows)?;
    assert_eq!(incomplete.selection, SelectionOutcome::Unsupported);
    assert_eq!(
        incomplete.unresolved,
        [SemanticUnresolved::PathNotAuthenticated]
    );
    assert!(incomplete.files.is_empty());
    Ok(())
}

fn scroll_reference(
    rows: &[super::super::model::RequirementRow],
) -> Result<&super::super::model::Occurrence, String> {
    rows.iter()
        .find(|row| row.requirement_id == "scroll.editor-preview-sync")
        .and_then(|row| {
            row.occurrences
                .iter()
                .find(|item| item.content == "state/{scroll.rs,scroll_sync/mod.rs}")
        })
        .ok_or("missing scroll synchronization file group".into())
}
