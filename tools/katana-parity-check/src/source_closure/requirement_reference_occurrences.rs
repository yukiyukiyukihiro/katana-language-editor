use std::ops::Range;

mod scanner;
mod syntax;

use syntax::classify;
pub(super) use syntax::{explicit_braced_file_paths, line_range_selector};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CandidateKind {
    File,
    Directory,
    SymbolCandidate,
    FileAndSymbol,
    FileLineRange,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceForm {
    Bare,
    CodeSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occurrence {
    pub requirement_id: String,
    pub span: Range<usize>,
    pub content_span: Range<usize>,
    pub delimiter_width: Option<usize>,
    pub source: String,
    pub kind: CandidateKind,
    pub form: ReferenceForm,
}

struct OccurrenceSpans {
    source: Range<usize>,
    content: Range<usize>,
    delimiter_width: Option<usize>,
}

pub struct ReferenceOccurrenceParser;

impl ReferenceOccurrenceParser {
    pub fn extract(requirement_id: &str, cell: &str) -> Vec<Occurrence> {
        let mut output = Vec::new();
        let bytes = cell.as_bytes();
        if cell.trim().is_empty() {
            Self::record(
                &mut output,
                requirement_id,
                cell,
                OccurrenceSpans {
                    source: 0..bytes.len(),
                    content: 0..bytes.len(),
                    delimiter_width: None,
                },
                CandidateKind::Unknown,
                ReferenceForm::Bare,
            );
            return output;
        }

        let mut cursor = 0;
        while cursor < bytes.len() {
            if bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            } else if bytes[cursor] == b'`' {
                cursor = Self::scan_code_span(requirement_id, cell, cursor, &mut output);
            } else {
                cursor = Self::scan_bare_token(requirement_id, cell, cursor, &mut output);
            }
        }
        output
    }

    fn record(
        output: &mut Vec<Occurrence>,
        requirement_id: &str,
        cell: &str,
        spans: OccurrenceSpans,
        kind: CandidateKind,
        form: ReferenceForm,
    ) {
        let source = cell[spans.source.clone()].to_owned();
        output.push(Occurrence {
            requirement_id: requirement_id.to_owned(),
            source,
            span: spans.source,
            content_span: spans.content,
            delimiter_width: spans.delimiter_width,
            kind,
            form,
        });
    }
}
