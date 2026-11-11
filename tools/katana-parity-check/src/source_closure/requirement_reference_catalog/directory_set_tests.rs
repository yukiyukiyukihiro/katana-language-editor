use super::{inventory, select};
use crate::source_closure::requirement_reference_catalog::{
    model::{Occurrence, SelectionOutcome, SemanticUnresolved},
    sources,
    tests::sdk_fixture::Fixture,
};

#[test]
fn tab_directory_lists_all_fixed_members_and_rejects_missing_sources() -> Result<(), String> {
    let inventory = inventory()?;
    let directory = inventory.first().ok_or("missing fixed directory")?;
    assert_eq!(directory.files.len(), 14);
    let paths: Vec<_> = directory
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    let fixture = Fixture::load_with_paths(&paths)?;
    let occurrence = tab_directory_occurrence(&fixture, &directory.path)?;
    assert_eq!(occurrence.selection, SelectionOutcome::FileSet);
    assert_eq!(occurrence.files, directory.files);
    assert_eq!(occurrence.unresolved, [SemanticUnresolved::ExecutionEffect]);
    rejects_missing_sources(occurrence)
}

fn tab_directory_occurrence<'a>(
    fixture: &'a Fixture,
    path: &str,
) -> Result<&'a Occurrence, String> {
    fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == "document.tab-operation-family")
        .and_then(|row| {
            row.occurrences
                .iter()
                .find(|item| item.content == format!("{path}/**"))
        })
        .ok_or_else(|| "missing directory occurrence".into())
}

fn rejects_missing_sources(occurrence: &Occurrence) -> Result<(), String> {
    let mut missing = occurrence.clone();
    missing.files.clear();
    missing.selection = SelectionOutcome::Unsupported;
    select(&mut missing, &sources::SourceIndex::new())?;
    assert!(missing.files.is_empty());
    assert_eq!(
        missing.unresolved,
        [SemanticUnresolved::PathNotAuthenticated]
    );
    Ok(())
}

#[test]
fn verifies_every_nested_member_of_the_fixed_git_tree() -> Result<(), String> {
    let root = crate::source_closure::fixed_reference::fixed_reference_root()?;
    let sdk = super::SdkSourceRoot::open(root)?;
    super::verify_sdk(&sdk)
}
