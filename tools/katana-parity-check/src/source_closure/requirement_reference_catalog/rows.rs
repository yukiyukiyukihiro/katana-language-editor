use super::model::{
    Occurrence, ReferenceForm, ReferenceKind, RequirementRow, SelectionOutcome, SemanticUnresolved,
    Span,
};
use crate::source_closure::requirement_reference_occurrences::{
    CandidateKind, Occurrence as ParsedOccurrence, ReferenceForm as ParserForm,
    ReferenceOccurrenceParser,
};

const START: &str = "## Editor Parity Requirements";
const END: &str = "### Non-Aggregate Authoring Leaf Catalog";
const SOURCE_COLUMN_INDEX: usize = 3;

pub(in crate::source_closure) fn collect(document: &str) -> Result<Vec<RequirementRow>, String> {
    let section_start = document
        .find(START)
        .ok_or("missing Editor Parity Requirements section")?
        + START.len();
    let remainder = &document[section_start..];
    let section_len = remainder.find(END).unwrap_or(remainder.len());
    let mut rows = Vec::new();
    let mut offset = section_start;
    for line in remainder[..section_len].split_inclusive('\n') {
        if let Some(row) = collect_row(line, offset)? {
            rows.push(row);
        }
        offset += line.len();
    }
    Ok(rows)
}

fn collect_row(line: &str, offset: usize) -> Result<Option<RequirementRow>, String> {
    let body = line.strip_suffix('\n').unwrap_or(line);
    let body = body.strip_suffix('\r').unwrap_or(body);
    if !body.starts_with("| `") {
        return Ok(None);
    }
    let columns = columns(body);
    let id = requirement_id(&columns)?;
    let source = source_column(&columns)?;
    let occurrences = collect_occurrences(&id, source.2, source.0, offset)?;
    Ok(Some(RequirementRow {
        requirement_id: id,
        row_span: Span {
            start: offset,
            end: offset + line.len(),
        },
        raw_row: line.into(),
        source_cell: source.2.into(),
        source_cell_span: Span {
            start: offset + source.0,
            end: offset + source.1,
        },
        occurrences,
    }))
}

fn requirement_id(columns: &[(usize, usize, &str)]) -> Result<String, String> {
    let id = columns
        .get(1)
        .ok_or("requirement row omits ID column")?
        .2
        .trim()
        .trim_matches('`')
        .to_string();
    if id.is_empty() {
        return Err("requirement row has an empty requirement ID".into());
    }
    Ok(id)
}

fn source_column<'a>(
    columns: &[(usize, usize, &'a str)],
) -> Result<(usize, usize, &'a str), String> {
    columns
        .get(SOURCE_COLUMN_INDEX)
        .copied()
        .ok_or_else(|| "requirement row omits source column".into())
}

fn collect_occurrences(
    id: &str,
    source_cell: &str,
    source_offset: usize,
    row_offset: usize,
) -> Result<Vec<Occurrence>, String> {
    ReferenceOccurrenceParser::extract(id, source_cell)
        .into_iter()
        .enumerate()
        .map(|(ordinal, occurrence)| {
            make_occurrence(ordinal, occurrence, source_cell, source_offset, row_offset)
        })
        .collect::<Result<Vec<_>, String>>()
}

fn make_occurrence(
    ordinal: usize,
    occurrence: ParsedOccurrence,
    source_cell: &str,
    source_offset: usize,
    row_offset: usize,
) -> Result<Occurrence, String> {
    let kind = map_kind(occurrence.kind);
    let form = map_form(occurrence.form);
    let content = source_cell
        .get(occurrence.content_span.clone())
        .ok_or("reference parser returned invalid cell content span")?;
    let (cell_span, content_span, document_span, document_content_span) =
        occurrence_spans(&occurrence, source_offset, row_offset);
    Ok(Occurrence {
        ordinal,
        raw: occurrence.source,
        content: content.to_string(),
        kind,
        form,
        delimiter_width: occurrence.delimiter_width,
        cell_span,
        content_span,
        document_span,
        document_content_span,
        candidates: Vec::new(),
        file: None,
        files: Vec::new(),
        line_range: None,
        selection: SelectionOutcome::Unsupported,
        unresolved: vec![SemanticUnresolved::UnsupportedSyntax],
    })
}

fn occurrence_spans(
    occurrence: &ParsedOccurrence,
    source_offset: usize,
    row_offset: usize,
) -> (Span, Span, Span, Span) {
    let cell_span = Span {
        start: occurrence.span.start,
        end: occurrence.span.end,
    };
    let content_span = Span {
        start: occurrence.content_span.start,
        end: occurrence.content_span.end,
    };
    let document_span = Span {
        start: row_offset + source_offset + cell_span.start,
        end: row_offset + source_offset + cell_span.end,
    };
    let document_content_span = Span {
        start: row_offset + source_offset + content_span.start,
        end: row_offset + source_offset + content_span.end,
    };
    (
        cell_span,
        content_span,
        document_span,
        document_content_span,
    )
}

fn map_kind(kind: CandidateKind) -> ReferenceKind {
    match kind {
        CandidateKind::File => ReferenceKind::File,
        CandidateKind::Directory => ReferenceKind::Directory,
        CandidateKind::SymbolCandidate => ReferenceKind::Symbol,
        CandidateKind::FileAndSymbol => ReferenceKind::FileAndSymbol,
        CandidateKind::FileLineRange => ReferenceKind::FileLineRange,
        CandidateKind::Unknown => ReferenceKind::Unknown,
    }
}

fn map_form(form: ParserForm) -> ReferenceForm {
    match form {
        ParserForm::Bare => ReferenceForm::Bare,
        ParserForm::CodeSpan => ReferenceForm::CodeSpan,
    }
}

fn columns(row: &str) -> Vec<(usize, usize, &str)> {
    let mut result = Vec::new();
    let mut start = 0;
    for (index, byte) in row.bytes().enumerate() {
        if byte == b'|' {
            result.push((start, index, &row[start..index]));
            start = index + 1;
        }
    }
    result.push((start, row.len(), &row[start..]));
    result
}
