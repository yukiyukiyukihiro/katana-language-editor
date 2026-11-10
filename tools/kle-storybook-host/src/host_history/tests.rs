use super::HostHistory;
use katana_language_editor::editing::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory,
};

mod capacity;
mod direct_transactions;
mod failures;
mod revision_overflow;

fn snapshot(
    text: &str,
    selection: ByteSelection,
    revision: u64,
    read_only: bool,
) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, selection, revision, read_only)
}

fn counts(actual: &HostHistory, legacy: &EditingHistory) {
    assert_eq!(
        (actual.undo_len(), actual.redo_len()),
        (legacy.undo_len(), legacy.redo_len())
    );
}

#[test]
fn direct_transactions_match_legacy_across_selection_and_branch() -> Result<(), EditingError> {
    direct_transactions::run()
}

#[test]
fn selection_only_and_failures_leave_history_unchanged() -> Result<(), EditingError> {
    failures::selection_and_undo()
}

#[test]
fn redo_failures_and_empty_readonly_match_legacy() -> Result<(), EditingError> {
    failures::redo()
}

#[test]
fn capacity_is_the_core_timeline_limit() -> Result<(), EditingError> {
    capacity::run()
}

#[test]
fn revision_overflow_keeps_undo_and_redo_unchanged() -> Result<(), EditingError> {
    revision_overflow::run()
}
