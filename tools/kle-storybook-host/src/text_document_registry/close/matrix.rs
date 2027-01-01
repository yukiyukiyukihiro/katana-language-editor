use super::super::{TestResult, active, same_host, with_fs};
use super::four_documents;
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, FunctionalEditorHost, TextDocumentRegistry};
use std::{fs, path::PathBuf};

const EXPECTED_ACTIVE: [[&str; 4]; 4] = [
    ["B", "A", "A", "A"],
    ["C", "A", "B", "B"],
    ["D", "D", "B", "C"],
    ["D", "D", "D", "C"],
];

#[test]
fn every_active_and_close_index_matches_literal_source_table() -> TestResult {
    for (active_index, row) in EXPECTED_ACTIVE.iter().enumerate() {
        for (closed_index, expected) in row.iter().enumerate() {
            with_fs(|root| assert_case(root, active_index, closed_index, expected))?;
        }
    }
    Ok(())
}

fn assert_case(
    root: &std::path::Path,
    active_index: usize,
    closed_index: usize,
    expected_active: &str,
) -> TestResult {
    let (mut registry, paths) = four_documents(root, None)?;
    registry.activate_text(&paths[active_index], false)?;
    let retained = capture_hosts(&registry)?;
    let closed_path = paths[closed_index].clone();
    let before_disk = capture_disk(&paths)?;
    assert_eq!(
        registry.force_close(closed_index),
        Some(closed_path.clone())
    );
    assert_eq!(capture_disk(&paths)?, before_disk);
    assert_remaining(&registry, &paths, &closed_path, expected_active, &retained)
}

fn capture_hosts(
    registry: &TextDocumentRegistry,
) -> TestResult<Vec<(PathBuf, FunctionalEditorHost, DocumentState)>> {
    registry
        .records
        .iter()
        .map(|record| {
            Ok((
                record.raw_path.clone(),
                explicit_text(record)?.clone(),
                explicit_text(record)?.state(),
            ))
        })
        .collect()
}

fn capture_disk(paths: &[PathBuf]) -> TestResult<Vec<Vec<u8>>> {
    paths
        .iter()
        .map(fs::read)
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn assert_remaining(
    registry: &TextDocumentRegistry,
    paths: &[PathBuf],
    closed: &std::path::Path,
    expected_active: &str,
    retained: &[(PathBuf, FunctionalEditorHost, DocumentState)],
) -> TestResult {
    let expected_paths = paths
        .iter()
        .filter(|path| path.as_path() != closed)
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(
        registry.paths().map(PathBuf::from).collect::<Vec<_>>(),
        expected_paths
    );
    let selected_path = closed
        .parent()
        .ok_or("temporary file parent")?
        .join(format!("{expected_active}.md"));
    assert_eq!(registry.active_path(), Some(selected_path.as_path()));
    let selected = active(registry)?;
    let original = retained
        .iter()
        .find(|(path, _, _)| path == &selected_path)
        .ok_or("selected host retained")?;
    assert!(same_host(selected, &original.1));
    assert_retained_states(registry, closed, retained)
}

fn assert_retained_states(
    registry: &TextDocumentRegistry,
    closed: &std::path::Path,
    retained: &[(PathBuf, FunctionalEditorHost, DocumentState)],
) -> TestResult {
    for (path, host, state) in retained
        .iter()
        .filter(|(path, _, _)| path.as_path() != closed)
    {
        let actual = registry
            .records
            .iter()
            .find(|record| record.raw_path == *path)
            .ok_or("retained registry record")?;
        assert!(same_host(explicit_text(actual)?, host));
        assert_eq!(explicit_text(actual)?.state(), *state);
    }
    Ok(())
}
