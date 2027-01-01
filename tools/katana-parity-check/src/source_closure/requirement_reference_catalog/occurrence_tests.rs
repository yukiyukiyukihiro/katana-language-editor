use super::super::{
    model::{ReferenceForm, ReferenceKind},
    rows,
};
use crate::source_closure::{
    requirement_reference_occurrences::{ReferenceForm as ParserForm, ReferenceOccurrenceParser},
    source_requirement_alias_ledger::{REQUIREMENTS, RequirementSourceAliasLedger},
};

#[test]
fn all_real_rows_match_legacy_content_without_deriving_offsets_from_it() -> Result<(), String> {
    let rows = rows::collect(REQUIREMENTS)?;
    let old = RequirementSourceAliasLedger::requirement_source_rows(REQUIREMENTS)?;
    assert_eq!(rows.len(), 145);
    assert_eq!(rows.len(), old.len());
    for (row, old) in rows.iter().zip(old) {
        assert_eq!(row.requirement_id, old.requirement_id);
        assert_eq!(row.source_cell.trim(), old.source_cell);
    }
    check_identity(REQUIREMENTS)
}

#[test]
fn repeated_unicode_crlf_and_untrimmed_cells_keep_every_parser_occurrence() -> Result<(), String> {
    let cell = "  日本語 `file.rs::go` ``file.rs::go`` file.rs:go `egui::TextEdit` crates/{a,b}.rs src/** mystery  ";
    let mut document = super::document(cell);
    let row = format!("| `R1` | status |{cell}| state |\r\n");
    document = document.replacen(&row, &row.repeat(2), 1);
    let rows = rows::collect(&document)?;
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].row_span, rows[1].row_span);
    assert_eq!(rows[0].source_cell, cell);
    assert!(rows[0].raw_row.ends_with("\r\n"));
    for kind in [
        ReferenceKind::Unknown,
        ReferenceKind::Symbol,
        ReferenceKind::File,
        ReferenceKind::Directory,
        ReferenceKind::FileAndSymbol,
    ] {
        assert!(rows[0].occurrences.iter().any(|item| item.kind == kind));
    }
    assert_eq!(
        rows[0]
            .occurrences
            .iter()
            .filter(|item| item.content == "file.rs::go")
            .count(),
        2
    );
    check_identity(&document)
}

#[test]
fn empty_and_malformed_code_cells_remain_explicit_occurrences() -> Result<(), String> {
    for cell in [
        "   ",
        " `unclosed.rs::go",
        " ```a.rs::go`` `b.rs`",
        "`a::{b,c}`",
    ] {
        check_identity(&super::document(cell))?;
        assert!(
            !rows::collect(&super::document(cell))?[0]
                .occurrences
                .is_empty()
        );
    }
    Ok(())
}

fn check_identity(document: &str) -> Result<(), String> {
    for row in rows::collect(document)? {
        assert_row_identity(document, &row)?;
    }
    Ok(())
}

fn assert_row_identity(
    document: &str,
    row: &super::super::model::RequirementRow,
) -> Result<(), String> {
    assert_eq!(
        document.get(row.row_span.start..row.row_span.end),
        Some(row.raw_row.as_str())
    );
    assert_eq!(
        document.get(row.source_cell_span.start..row.source_cell_span.end),
        Some(row.source_cell.as_str())
    );
    let parsed = ReferenceOccurrenceParser::extract(&row.requirement_id, &row.source_cell);
    assert_eq!(parsed.len(), row.occurrences.len());
    for (ordinal, (item, parsed)) in row.occurrences.iter().zip(parsed).enumerate() {
        assert_occurrence_identity(document, row, ordinal, item, parsed);
    }
    Ok(())
}

fn assert_occurrence_identity(
    document: &str,
    row: &super::super::model::RequirementRow,
    ordinal: usize,
    item: &super::super::model::Occurrence,
    parsed: crate::source_closure::requirement_reference_occurrences::Occurrence,
) {
    assert_parser_occurrence_fields(ordinal, item, &parsed);
    assert_source_occurrence_spans(document, row, item);
}

fn assert_parser_occurrence_fields(
    ordinal: usize,
    item: &super::super::model::Occurrence,
    parsed: &crate::source_closure::requirement_reference_occurrences::Occurrence,
) {
    assert_eq!(item.ordinal, ordinal);
    assert_eq!(item.raw, parsed.source);
    assert_eq!(item.delimiter_width, parsed.delimiter_width);
    assert_eq!(
        item.form,
        match parsed.form {
            ParserForm::Bare => ReferenceForm::Bare,
            ParserForm::CodeSpan => ReferenceForm::CodeSpan,
        }
    );
    assert_eq!(item.cell_span.start..item.cell_span.end, parsed.span);
    assert_eq!(
        item.content_span.start..item.content_span.end,
        parsed.content_span
    );
}

fn assert_source_occurrence_spans(
    document: &str,
    row: &super::super::model::RequirementRow,
    item: &super::super::model::Occurrence,
) {
    assert_eq!(
        document.get(item.document_span.start..item.document_span.end),
        Some(item.raw.as_str())
    );
    assert_eq!(
        document.get(item.document_content_span.start..item.document_content_span.end),
        Some(item.content.as_str())
    );
    assert_eq!(
        row.source_cell
            .get(item.cell_span.start..item.cell_span.end),
        Some(item.raw.as_str())
    );
    assert_eq!(
        row.source_cell
            .get(item.content_span.start..item.content_span.end),
        Some(item.content.as_str())
    );
    assert_occurrence_offsets(row, item);
}

fn assert_occurrence_offsets(
    row: &super::super::model::RequirementRow,
    item: &super::super::model::Occurrence,
) {
    assert_eq!(
        item.document_span.start,
        row.source_cell_span.start + item.cell_span.start
    );
    assert_eq!(
        item.document_content_span.end,
        row.source_cell_span.start + item.content_span.end
    );
}
