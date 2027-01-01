use super::model::{
    FileIdentity, Occurrence, SelectionOutcome, SemanticUnresolved, Span, SyntaxEvidence,
};
use super::sources::AuthenticatedFile;
use crate::source_closure::fingerprint::sha256_hex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileLineRangeIdentity {
    pub(super) file: FileIdentity,
    pub(super) first_line: usize,
    pub(super) last_line: usize,
    pub(super) excerpt: SyntaxEvidence,
}

pub(super) fn select(
    occurrence: &mut Occurrence,
    path: &str,
    file: &AuthenticatedFile,
    first: usize,
    last: usize,
) {
    let identity = FileIdentity {
        path: path.into(),
        sha256: file.sha256.clone(),
    };
    let Some(range) = capture(&identity, &file.source_utf8, first, last) else {
        occurrence.unresolved = vec![SemanticUnresolved::LineRangeOutOfBounds];
        return;
    };
    occurrence.file = Some(identity);
    occurrence.line_range = Some(range);
    occurrence.selection = SelectionOutcome::FileLineRange;
    occurrence.unresolved = vec![
        SemanticUnresolved::ControlFlow,
        SemanticUnresolved::ExecutionEffect,
    ];
}

pub(super) fn capture(
    file: &FileIdentity,
    source: &str,
    first: usize,
    last: usize,
) -> Option<FileLineRangeIdentity> {
    let span = line_bounds(source, first, last)?;
    let raw = source.get(span.start..span.end)?;
    Some(FileLineRangeIdentity {
        file: file.clone(),
        first_line: first,
        last_line: last,
        excerpt: SyntaxEvidence {
            sha256: sha256_hex(raw.as_bytes()),
            raw: raw.into(),
            span,
        },
    })
}

fn line_bounds(source: &str, first: usize, last: usize) -> Option<Span> {
    if first == 0 || first > last {
        return None;
    }
    let mut start = None;
    let mut offset = 0;
    for (index, line) in source.split_inclusive('\n').enumerate() {
        let number = index + 1;
        if number == first {
            start = Some(offset);
        }
        offset += line.len();
        if number == last {
            return Some(Span {
                start: start?,
                end: offset,
            });
        }
    }
    None
}

#[cfg(test)]
#[path = "line_ranges_tests.rs"]
mod tests;
