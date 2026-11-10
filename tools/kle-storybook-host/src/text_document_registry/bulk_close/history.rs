use super::support::{
    NAMES, REMOVALS, Saved, assert_layout, assert_queue, capture, closed_slots, loaded, set_pins,
};
use super::{TestResult, TextDocumentRegistry, edit, history, with_fs};

const FIRST_READONLY_SLOT: usize = 2;
const SECOND_READONLY_SLOT: usize = 3;
const HISTORY_SELECTION_START: usize = 5;
const HISTORY_SELECTION_END: usize = 2;
const REDO_SELECTION_START: usize = 4;
const REDO_SELECTION_END: usize = 1;
const RETAINED_PIN_MASK: u8 = 5;
use crate::text_document_registry::tests::explicit_text;
use crate::{FunctionalEditorHost, HostError};
use katana_language_editor::editing::{ByteSelection, EditingError};
use std::{fs, path::Path};

const TEXTS: [(&str, &str); 2] = [("A-one", "A-two"), ("B-one", "B-two")];

#[test]
fn every_bulk_preserves_all_rc_history_and_kept_and_closed_readonly_hosts() -> TestResult {
    with_fs(|root| {
        for (operation, index) in REMOVALS {
            let mut registry = prepared(root)?;
            let before = capture(&registry)?;
            let disk = read_disk(&before)?;
            operation.apply(&mut registry, index);
            assert_layout(&registry, &before, &[0, 2], Some(0))?;
            assert_queue(
                &registry,
                &closed_slots(&before, &[1, SECOND_READONLY_SLOT]),
            );
            assert_eq!(read_disk(&before)?, disk);
            assert_histories(&before)?;
            assert_eq!(read_disk(&before)?, disk);
        }
        Ok(())
    })
}

pub(super) fn prepared(root: &Path) -> TestResult<TextDocumentRegistry> {
    let mut registry = loaded(root, NAMES, &[FIRST_READONLY_SLOT, SECOND_READONLY_SLOT])?;
    set_pins(&mut registry, RETAINED_PIN_MASK);
    registry.active = Some(1);
    for (record, (first, second)) in registry.records.iter().zip(TEXTS) {
        prepare_history(explicit_text(record)?, first, second)?;
    }
    assert_readonly(explicit_text(&registry.records[FIRST_READONLY_SLOT])?)?;
    assert_readonly(explicit_text(&registry.records[SECOND_READONLY_SLOT])?)?;
    Ok(registry)
}

fn prepare_history(host: &FunctionalEditorHost, first: &str, second: &str) -> TestResult {
    edit(
        host,
        first,
        ByteSelection::new(HISTORY_SELECTION_START, HISTORY_SELECTION_END),
    )?;
    edit(
        host,
        second,
        ByteSelection::new(REDO_SELECTION_START, REDO_SELECTION_END),
    )?;
    history(host, false)?;
    let state = host.state();
    assert_eq!(state.text, first);
    assert_eq!(
        state.selection,
        ByteSelection::new(HISTORY_SELECTION_START, HISTORY_SELECTION_END)
    );
    assert_eq!((state.undo_len, state.redo_len), (1, 1));
    assert!(state.dirty);
    Ok(())
}

pub(super) fn assert_histories(before: &[Saved]) -> TestResult {
    for (item, (first, second)) in before.iter().zip(TEXTS) {
        assert_history(&item.host, first, second)?;
    }
    assert_readonly(&before[FIRST_READONLY_SLOT].host)?;
    assert_readonly(&before[SECOND_READONLY_SLOT].host)
}

fn assert_history(host: &FunctionalEditorHost, first: &str, second: &str) -> TestResult {
    let before = host.state();
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, second);
    assert_eq!(
        redone.selection,
        ByteSelection::new(REDO_SELECTION_START, REDO_SELECTION_END)
    );
    assert_eq!(redone.revision, before.revision + 1);
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    assert!(redone.dirty);
    history(host, false)?;
    let undone = host.state();
    assert_eq!(undone.text, first);
    assert_eq!(
        undone.selection,
        ByteSelection::new(HISTORY_SELECTION_START, HISTORY_SELECTION_END)
    );
    assert_eq!(undone.revision, before.revision + 2);
    assert_eq!((undone.undo_len, undone.redo_len), (1, 1));
    assert!(undone.dirty);
    Ok(())
}

fn assert_readonly(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert!(before.read_only);
    let error = edit(host, "blocked", ByteSelection::new(0, 0))
        .err()
        .ok_or("readonly edit unexpectedly succeeded")?;
    assert!(matches!(error, HostError::Editing(EditingError::ReadOnly)));
    assert_eq!(host.state(), before);
    Ok(())
}

fn read_disk(before: &[Saved]) -> TestResult<Vec<Vec<u8>>> {
    before
        .iter()
        .map(|item| fs::read(&item.path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}
