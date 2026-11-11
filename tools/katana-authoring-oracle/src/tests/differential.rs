use std::error::Error;

use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditingError};
use katana_language_editor::markdown::{MarkdownEditor, MarkdownOperation};
use katana_ui::app_action::MarkdownAuthoringOp;
use katana_ui::views::panels::editor::authoring::MarkdownAuthoringOps;

use super::differential_support::{
    CaseMismatch, FIRST_BYTE_OFFSET, INITIAL_REVISION, MULTIBYTE_UTF8_LEN, MismatchReport,
    SINGLE_BYTE_OFFSET, Utf8Boundaries,
};
use super::operations::{OPERATION_COUNT, OPERATION_PAIRS};

pub(super) const EXPECTED_COMPARISONS: usize = 12_720;

pub(super) const FIXTURES: [&str; 7] = [
    "",
    "x",
    "é⭐️日本語",
    "a\nb\n",
    "a\r\nb\r\n",
    "\n\nblank\n\n",
    "  trailing  \n",
];

struct Comparison<'a> {
    kle_op: MarkdownOperation,
    text: &'a str,
    selection: ByteSelection,
    expected_text: &'a str,
    actual_text: &'a str,
    expected_selection: ByteSelection,
    actual_selection: ByteSelection,
}

impl Comparison<'_> {
    fn mismatch(&self) -> Option<CaseMismatch> {
        let invalid_reference_cursor = self
            .expected_selection
            .validate(self.expected_text)
            .is_err();
        if self.actual_text == self.expected_text
            && self.actual_selection.anchor() == self.expected_selection.anchor()
            && self.actual_selection.focus() == self.expected_selection.focus()
            && !invalid_reference_cursor
        {
            return None;
        }
        Some(CaseMismatch {
            details: self.mismatch_details(invalid_reference_cursor),
            invalid_reference_cursor,
        })
    }

    fn mismatch_details(&self, invalid_reference_cursor: bool) -> String {
        let Self {
            kle_op,
            text,
            selection,
            expected_text,
            actual_text,
            expected_selection,
            actual_selection,
        } = self;
        format!(
            "op={kle_op:?}, input={text:?}, input_selection={selection:?}, expected_text={expected_text:?}, actual_text={actual_text:?}, expected_selection=({}, {}), actual_selection=({}, {}), invalid_reference_cursor={invalid_reference_cursor}",
            expected_selection.anchor,
            expected_selection.focus,
            actual_selection.anchor,
            actual_selection.focus
        )
    }
}

fn compare_operation(
    text: &str,
    selection: ByteSelection,
    kle_op: MarkdownOperation,
    reference_op: MarkdownAuthoringOp,
) -> Result<Option<CaseMismatch>, Box<dyn Error>> {
    let snapshot = DocumentSnapshot::new(text, selection, INITIAL_REVISION, false)?;
    let transaction = MarkdownEditor::transform(&snapshot, kle_op)?;
    let actual = transaction.apply(&snapshot)?;
    let expected =
        MarkdownAuthoringOps::apply(text, selection.anchor, selection.focus, reference_op);
    Ok(Comparison {
        kle_op,
        text,
        selection,
        expected_text: &expected.buffer,
        actual_text: actual.text(),
        expected_selection: ByteSelection::new(expected.cursor_start, expected.cursor_end),
        actual_selection: actual.selection(),
    }
    .mismatch())
}

fn compare_operations(
    text: &str,
    selection: ByteSelection,
) -> Result<MismatchReport, Box<dyn Error>> {
    let mut report = MismatchReport::default();
    for (kle_op, reference_op) in OPERATION_PAIRS {
        if let Some(details) = compare_operation(text, selection, kle_op, reference_op)? {
            report.record(details);
        }
    }
    Ok(report)
}

fn compare_focuses(
    text: &str,
    anchor: usize,
    boundaries: &[usize],
) -> Result<(usize, MismatchReport), Box<dyn Error>> {
    let mut report = MismatchReport::default();
    let mut comparisons = 0;
    for &focus in boundaries {
        let selection = ByteSelection::new(anchor, focus);
        report.merge(compare_operations(text, selection)?);
        comparisons += OPERATION_COUNT;
    }
    Ok((comparisons, report))
}

fn compare_fixture(text: &str) -> Result<(usize, MismatchReport), Box<dyn Error>> {
    let boundaries = Utf8Boundaries::collect(text);
    let mut report = MismatchReport::default();
    let mut comparisons = 0;
    for &anchor in &boundaries {
        let (count, cases) = compare_focuses(text, anchor, &boundaries)?;
        comparisons += count;
        report.merge(cases);
    }
    Ok((comparisons, report))
}

#[test]
fn all_operations_match_reference_for_every_boundary_pair() -> Result<(), Box<dyn Error>> {
    let mut report = MismatchReport::default();
    let mut comparisons = 0;
    for fixture in FIXTURES {
        let (count, mismatches) = compare_fixture(fixture)?;
        comparisons += count;
        report.merge(mismatches);
    }
    assert_eq!(
        comparisons, EXPECTED_COMPARISONS,
        "reference differential comparison coverage changed"
    );
    println!("reference differential comparisons: {comparisons}");
    assert!(
        report.total == 0,
        "{} differential mismatches ({} invalid reference cursors); first {}: {:?}",
        report.total,
        report.invalid_reference_cursors,
        report.samples.len(),
        report.samples
    );
    Ok(())
}

#[test]
fn invalid_utf8_offsets_and_read_only_are_rejected_by_kle() {
    let invalid = DocumentSnapshot::new(
        "é",
        ByteSelection::new(SINGLE_BYTE_OFFSET, SINGLE_BYTE_OFFSET),
        INITIAL_REVISION,
        false,
    );
    assert!(matches!(
        invalid,
        Err(EditingError::InvalidByteOffset {
            offset: SINGLE_BYTE_OFFSET,
            len: MULTIBYTE_UTF8_LEN
        })
    ));
    let readonly = DocumentSnapshot::new(
        "text",
        ByteSelection::new(FIRST_BYTE_OFFSET, FIRST_BYTE_OFFSET),
        INITIAL_REVISION,
        true,
    );
    let result =
        readonly.and_then(|snapshot| MarkdownEditor::transform(&snapshot, MarkdownOperation::Bold));
    assert!(matches!(result, Err(EditingError::ReadOnly)));
}
