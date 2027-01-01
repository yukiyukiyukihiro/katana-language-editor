use super::{
    CandidateKind, Occurrence, OccurrenceSpans, ReferenceForm, ReferenceOccurrenceParser, classify,
};

impl ReferenceOccurrenceParser {
    pub(super) fn scan_code_span(
        requirement_id: &str,
        cell: &str,
        start: usize,
        output: &mut Vec<Occurrence>,
    ) -> usize {
        let bytes = cell.as_bytes();
        let width = backtick_run(bytes, start);
        let content_start = start + width;
        let (content_end, end, kind) = match find_delimiter(bytes, content_start, width) {
            Some(content_end) => (
                content_end,
                content_end + width,
                classify(&cell[content_start..content_end]),
            ),
            None => (bytes.len(), bytes.len(), CandidateKind::Unknown),
        };
        Self::record(
            output,
            requirement_id,
            cell,
            OccurrenceSpans {
                source: start..end,
                content: content_start..content_end,
                delimiter_width: Some(width),
            },
            kind,
            ReferenceForm::CodeSpan,
        );
        end
    }

    pub(super) fn scan_bare_token(
        requirement_id: &str,
        cell: &str,
        start: usize,
        output: &mut Vec<Occurrence>,
    ) -> usize {
        let (end, balanced) = bare_token_end(cell.as_bytes(), start);
        let kind = if balanced {
            classify(&cell[start..end])
        } else {
            CandidateKind::Unknown
        };
        Self::record(
            output,
            requirement_id,
            cell,
            OccurrenceSpans {
                source: start..end,
                content: start..end,
                delimiter_width: None,
            },
            kind,
            ReferenceForm::Bare,
        );
        end
    }
}

fn bare_token_end(bytes: &[u8], start: usize) -> (usize, bool) {
    let mut cursor = start;
    let mut depth = 0usize;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'{' => depth += 1,
            b'}' if depth > 0 => depth -= 1,
            b'}' => return (cursor + 1, false),
            byte if depth == 0 && (byte.is_ascii_whitespace() || is_separator(byte)) => break,
            _ => {}
        }
        cursor += 1;
    }
    if depth != 0 {
        (bytes.len(), false)
    } else if cursor == start {
        (start + 1, false)
    } else {
        (cursor, true)
    }
}

fn find_delimiter(bytes: &[u8], mut cursor: usize, width: usize) -> Option<usize> {
    while cursor < bytes.len() {
        if bytes[cursor] == b'`' {
            let run_width = backtick_run(bytes, cursor);
            if run_width == width {
                return Some(cursor);
            }
            cursor += run_width;
        } else {
            cursor += 1;
        }
    }
    None
}

fn backtick_run(bytes: &[u8], start: usize) -> usize {
    bytes[start..]
        .iter()
        .take_while(|byte| **byte == b'`')
        .count()
}

fn is_separator(byte: u8) -> bool {
    matches!(byte, b',' | b';' | b'(' | b')' | b'[' | b']')
}
