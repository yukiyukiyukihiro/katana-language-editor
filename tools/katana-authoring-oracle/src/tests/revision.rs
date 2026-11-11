use std::error::Error;
use std::path::PathBuf;

use katana_core::document::Document as ReferenceDocument;
use katana_language_editor::editing::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingHistory,
};
use katana_language_editor::markdown::MarkdownEditor;
use katana_ui::views::panels::editor::authoring::MarkdownAuthoringOps;

use super::differential::{EXPECTED_COMPARISONS, FIXTURES};
use super::differential_support::{INITIAL_REVISION, Utf8Boundaries};
use super::operations::OPERATION_PAIRS;

const TEXT: &str = "日本語⭐️";

struct ExpectedDocumentState {
    buffer: &'static str,
    revision: u64,
    saved_revision: u64,
    is_dirty: bool,
}

impl ExpectedDocumentState {
    fn initial(revision: u64) -> Self {
        Self {
            buffer: TEXT,
            revision,
            saved_revision: revision,
            is_dirty: false,
        }
    }

    fn edited() -> Self {
        Self {
            buffer: TEXT,
            revision: 1,
            saved_revision: 0,
            is_dirty: true,
        }
    }
}

fn reference_document(state: &ExpectedDocumentState) -> ReferenceDocument {
    let mut document = ReferenceDocument::new(PathBuf::from("revision.md"), state.buffer);
    document.revision = state.revision;
    document.saved_revision = state.saved_revision;
    document.is_dirty = state.is_dirty;
    document
}

fn compare_operation_revision(
    text: &str,
    selection: ByteSelection,
    kle_op: katana_language_editor::markdown::MarkdownOperation,
    reference_op: katana_ui::app_action::MarkdownAuthoringOp,
) -> Result<(), Box<dyn Error>> {
    let mut reference = ReferenceDocument::new(PathBuf::from("revision.md"), text);
    let expected =
        MarkdownAuthoringOps::apply(text, selection.anchor, selection.focus, reference_op);
    reference.update_buffer(expected.buffer);

    let snapshot = DocumentSnapshot::new(text, selection, INITIAL_REVISION, false)?;
    let transaction = MarkdownEditor::transform(&snapshot, kle_op)?;
    let actual = transaction.apply(&snapshot)?;
    assert_eq!(actual.revision(), reference.revision);
    Ok(())
}

fn compare_focus_revisions(
    text: &str,
    anchor: usize,
    focus: usize,
) -> Result<usize, Box<dyn Error>> {
    for (kle_op, reference_op) in OPERATION_PAIRS {
        compare_operation_revision(
            text,
            ByteSelection::new(anchor, focus),
            kle_op,
            reference_op,
        )?;
    }
    Ok(OPERATION_PAIRS.len())
}

fn compare_anchor_revisions(text: &str, anchor: usize) -> Result<usize, Box<dyn Error>> {
    let boundaries = Utf8Boundaries::collect(text);
    let mut comparisons = 0;
    for focus in boundaries {
        comparisons += compare_focus_revisions(text, anchor, focus)?;
    }
    Ok(comparisons)
}

#[test]
fn all_differential_cases_match_reference_revision() -> Result<(), Box<dyn Error>> {
    let mut comparisons = 0;
    for fixture in FIXTURES {
        for anchor in Utf8Boundaries::collect(fixture) {
            comparisons += compare_anchor_revisions(fixture, anchor)?;
        }
    }
    assert_eq!(comparisons, EXPECTED_COMPARISONS);
    Ok(())
}

#[test]
fn unchanged_replacement_preserves_reference_and_history_revisions() -> Result<(), Box<dyn Error>> {
    for revision in [0, 7, u64::MAX] {
        let expected = ExpectedDocumentState::initial(revision);
        let mut reference = reference_document(&expected);
        reference.update_buffer(TEXT);

        let snapshot =
            DocumentSnapshot::new(TEXT, ByteSelection::new(0, TEXT.len()), revision, false)?;
        let transaction = EditTransaction::replace_selection(&snapshot, TEXT)?;
        let mut history = EditingHistory::new();
        let actual = history.apply(&snapshot, transaction)?;

        assert_eq!(reference.buffer, expected.buffer);
        assert_eq!(reference.revision, expected.revision);
        assert_eq!(reference.saved_revision, expected.saved_revision);
        assert_eq!(reference.is_dirty, expected.is_dirty);
        assert_eq!(actual.text(), expected.buffer);
        assert_eq!(actual.revision(), expected.revision);
        assert_eq!(actual.selection(), ByteSelection::new(15, 15));
        assert_eq!(history.undo_len(), 0);
        assert_eq!(history.redo_len(), 0);
    }
    Ok(())
}

#[test]
fn changed_replacement_matches_reference_buffer_and_revision() -> Result<(), Box<dyn Error>> {
    let mut reference = ReferenceDocument::new(PathBuf::from("revision.md"), "前old後");
    reference.update_buffer(TEXT);
    let expected = ExpectedDocumentState::edited();

    let snapshot =
        DocumentSnapshot::new("前old後", ByteSelection::new(0, "前old後".len()), 0, false)?;
    let transaction = EditTransaction::replace_selection(&snapshot, TEXT)?;
    let mut history = EditingHistory::new();
    let actual = history.apply(&snapshot, transaction)?;

    assert_eq!(reference.buffer, expected.buffer);
    assert_eq!(reference.revision, expected.revision);
    assert_eq!(reference.saved_revision, expected.saved_revision);
    assert_eq!(reference.is_dirty, expected.is_dirty);
    assert_eq!(actual.text(), expected.buffer);
    assert_eq!(actual.revision(), expected.revision);
    assert_eq!(actual.selection(), ByteSelection::new(15, 15));
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
    Ok(())
}
