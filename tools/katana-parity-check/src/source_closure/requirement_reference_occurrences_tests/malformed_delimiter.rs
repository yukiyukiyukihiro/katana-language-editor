use super::super::requirement_reference_occurrences::{CandidateKind, ReferenceOccurrenceParser};

#[test]
fn blank_and_unclosed_constructs_are_explicit_unknowns() {
    for cell in ["", " \r\n ", "`unterminated", "src/{alpha,beta.rs"] {
        let items = ReferenceOccurrenceParser::extract("R", cell);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, CandidateKind::Unknown);
        assert_eq!(&cell[items[0].span.clone()], items[0].source);
    }
}

#[test]
fn malformed_composites_remain_unknown() {
    for cell in ["file.rs::???", "file.rs::", "/foo?.rs"] {
        assert_eq!(
            ReferenceOccurrenceParser::extract("R", cell)[0].kind,
            CandidateKind::Unknown
        );
    }
}

#[test]
fn malformed_directory_candidates_remain_unknown() {
    for cell in ["???/**", "src/{bad/**"] {
        assert_eq!(
            ReferenceOccurrenceParser::extract("R", cell)[0].kind,
            CandidateKind::Unknown
        );
    }
}

#[test]
fn mismatched_backtick_run_width_is_not_partially_matched() {
    let cell = "``src/a.rs```";
    let item = &ReferenceOccurrenceParser::extract("R", cell)[0];
    assert_eq!(item.kind, CandidateKind::Unknown);
    assert_eq!(item.source, cell);
    assert_eq!(item.delimiter_width, Some(2));
}

#[test]
fn unmatched_shorter_run_does_not_prevent_later_exact_close() {
    let cell = "``src`/a.rs``";
    let item = &ReferenceOccurrenceParser::extract("R", cell)[0];
    assert_eq!(item.kind, CandidateKind::Unknown);
    assert_eq!(item.content_span, 2..cell.len() - 2);
    assert_eq!(&cell[item.content_span.clone()], "src`/a.rs");
    assert_eq!(item.delimiter_width, Some(2));
    assert_eq!(&cell[item.span.clone()], cell);
}
