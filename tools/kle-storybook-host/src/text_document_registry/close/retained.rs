use super::super::{TestResult, edit, history, same_host, with_fs};
use super::four_documents;
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, FunctionalEditorHost, HostError, TextDocumentRegistry};
use katana_language_editor::editing::{ByteSelection, EditingError};
use std::fs;

const WRITABLE_HOST_COUNT: usize = 3;
const READONLY_DOCUMENT_SLOT: usize = 3;
const EDIT_SELECTION_START: usize = 5;
const REDO_SELECTION_END: usize = 5;

#[test]
fn surviving_hosts_keep_state_history_and_readonly_behavior() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = four_documents(root, Some(READONLY_DOCUMENT_SLOT))?;
        let hosts = capture_hosts(&registry)?;
        edit_three_writable_hosts(&hosts)?;
        assert_readonly_host(&hosts[READONLY_DOCUMENT_SLOT].1)?;
        let disk = hosts
            .iter()
            .map(|(path, _)| fs::read(path))
            .collect::<std::io::Result<Vec<_>>>()?;
        let before = hosts
            .iter()
            .map(|(_, host)| host.state())
            .collect::<Vec<_>>();
        assert_eq!(registry.force_close(2), Some(paths[2].clone()));
        assert_eq!(
            hosts
                .iter()
                .map(|(path, _)| fs::read(path))
                .collect::<std::io::Result<Vec<_>>>()?,
            disk
        );
        assert_preserved_and_operational(&registry, &hosts, &before)
    })
}

fn capture_hosts(
    registry: &TextDocumentRegistry,
) -> TestResult<Vec<(std::path::PathBuf, FunctionalEditorHost)>> {
    registry
        .records
        .iter()
        .map(|record| Ok((record.raw_path.clone(), explicit_text(record)?.clone())))
        .collect()
}

fn edit_three_writable_hosts(hosts: &[(std::path::PathBuf, FunctionalEditorHost)]) -> TestResult {
    for (index, (_, host)) in hosts.iter().take(WRITABLE_HOST_COUNT).enumerate() {
        edit(
            host,
            &format!("{index}-one"),
            ByteSelection::new(EDIT_SELECTION_START, 2),
        )?;
        edit(
            host,
            &format!("{index}-two"),
            ByteSelection::new(2, REDO_SELECTION_END),
        )?;
        history(host, false)?;
        let state = host.state();
        assert!(state.undo_len > 0);
        assert!(state.redo_len > 0);
        assert!(state.dirty);
        assert_eq!(state.selection, ByteSelection::new(EDIT_SELECTION_START, 2));
    }
    Ok(())
}

fn assert_readonly_host(host: &FunctionalEditorHost) -> TestResult {
    let state = host.state();
    assert!(state.read_only);
    let error = edit(host, "cannot-edit", ByteSelection::new(0, 0))
        .err()
        .ok_or("readonly edit must fail")?;
    assert!(matches!(error, HostError::Editing(EditingError::ReadOnly)));
    Ok(())
}

fn assert_preserved_and_operational(
    registry: &TextDocumentRegistry,
    hosts: &[(std::path::PathBuf, FunctionalEditorHost)],
    before: &[DocumentState],
) -> TestResult {
    for index in [0, 1, READONLY_DOCUMENT_SLOT] {
        let (path, host) = &hosts[index];
        let actual = registry
            .records
            .iter()
            .find(|record| record.raw_path == *path)
            .ok_or("retained document")?;
        assert!(same_host(explicit_text(actual)?, host));
        assert_eq!(explicit_text(actual)?.state(), before[index]);
    }
    assert_readonly_host(&hosts[READONLY_DOCUMENT_SLOT].1)?;
    assert_undo_redo(&hosts[0].1)
}

fn assert_undo_redo(host: &FunctionalEditorHost) -> TestResult {
    history(host, true)?;
    assert_eq!(host.state().text, "0-two");
    assert!(host.state().undo_len > 0);
    assert_eq!(host.state().redo_len, 0);
    history(host, false)?;
    assert_eq!(host.state().text, "0-one");
    assert!(host.state().undo_len > 0);
    assert!(host.state().redo_len > 0);
    Ok(())
}
