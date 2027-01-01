use super::requirement_reference_occurrences::{
    CandidateKind, ReferenceForm, ReferenceOccurrenceParser,
};

mod malformed_delimiter;

#[test]
fn preserves_repetition_order_and_requirement_id() {
    let cell = "src/a.rs src/b.rs src/a.rs";
    let occurrences = ReferenceOccurrenceParser::extract("REQ-1", cell);
    assert_eq!(occurrences.len(), 3);
    assert_eq!(occurrences[0].source, "src/a.rs");
    assert_eq!(occurrences[1].source, "src/b.rs");
    assert_eq!(occurrences[2].source, "src/a.rs");
    assert!(
        occurrences
            .iter()
            .all(|item| item.requirement_id == "REQ-1")
    );
}

#[test]
fn spans_are_utf8_byte_ranges_and_preserve_crlf() {
    let cell = "説明\r\n`src/日本語.rs`";
    let item = &ReferenceOccurrenceParser::extract("R", cell)[0];
    assert_eq!(&cell[item.span.clone()], item.source);
    assert_eq!(item.source, "説明");
    let code = &ReferenceOccurrenceParser::extract("R", cell)[1];
    assert_eq!(&cell[code.span.clone()], "`src/日本語.rs`");
    assert_eq!(item.form, ReferenceForm::Bare);
    assert_eq!(code.form, ReferenceForm::CodeSpan);
}

#[test]
fn classifies_file_directory_symbols_and_composites() {
    let values = [
        ("src/lib.rs", CandidateKind::File),
        ("src/module/**", CandidateKind::Directory),
        ("crate::module::Thing", CandidateKind::SymbolCandidate),
        ("src/lib.rs::Thing", CandidateKind::FileAndSymbol),
        ("src/lib.rs:104-110", CandidateKind::FileLineRange),
    ];
    for (source, expected) in values {
        assert_eq!(
            ReferenceOccurrenceParser::extract("R", source)[0].kind,
            expected
        );
    }
}

#[test]
fn numeric_symbol_segment_is_unknown() {
    assert_eq!(
        ReferenceOccurrenceParser::extract("R", "123::Thing")[0].kind,
        CandidateKind::Unknown
    );
}

#[test]
fn brace_comma_is_not_expanded_or_split() {
    let cell = "src/{alpha,beta}.rs";
    let items = ReferenceOccurrenceParser::extract("R", cell);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].source, cell);
    assert_eq!(items[0].kind, CandidateKind::File);
}

#[test]
fn backtick_delimiter_width_and_content_are_consistent() {
    let cell = "`src/a.rs` ``src/b.rs``";
    let items = ReferenceOccurrenceParser::extract("R", cell);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].source, "`src/a.rs`");
    assert_eq!(items[1].source, "``src/b.rs``");
    assert!(
        items
            .iter()
            .all(|item| cell[item.span.clone()] == item.source)
    );
}

#[test]
fn unknown_bare_syntax_is_retained() {
    let item = &ReferenceOccurrenceParser::extract("R", "???")[0];
    assert_eq!(item.kind, CandidateKind::Unknown);
    assert_eq!(item.source, "???");
}

#[test]
fn single_words_are_raw_unknown_candidates_not_symbols() {
    let item = &ReferenceOccurrenceParser::extract("R", "explanatory")[0];
    assert_eq!(item.source, "explanatory");
    assert_eq!(item.kind, CandidateKind::Unknown);
}

#[test]
fn separator_only_input_is_not_dropped() {
    for cell in [",", ";()[]"] {
        let items = ReferenceOccurrenceParser::extract("R", cell);
        assert!(!items.is_empty());
        assert!(items.iter().all(|item| item.kind == CandidateKind::Unknown));
        assert!(items.iter().all(|item| !item.source.is_empty()));
    }
}

#[test]
fn balanced_brace_file_candidate_is_kept_without_expansion() {
    let cell = "src/{alpha,beta}.rs";
    let items = ReferenceOccurrenceParser::extract("R", cell);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].source, cell);
    assert_eq!(items[0].kind, CandidateKind::File);
}

#[test]
fn code_span_ranges_and_delimiter_width_are_typed() {
    let cell = "``src/a.rs``";
    let item = &ReferenceOccurrenceParser::extract("R", cell)[0];
    assert_eq!(item.span, 0..cell.len());
    assert_eq!(item.content_span, 2..cell.len() - 2);
    assert_eq!(item.delimiter_width, Some(2));
    assert_eq!(&cell[item.content_span.clone()], "src/a.rs");
}

#[test]
fn adjacent_code_span_and_bare_candidate_remain_separate() {
    let cell = "`src/a.rs`src/b.rs";
    let items = ReferenceOccurrenceParser::extract("R", cell);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].source, "`src/a.rs`");
    assert_eq!(items[0].form, ReferenceForm::CodeSpan);
    assert_eq!(items[1].source, "src/b.rs");
    assert_eq!(items[1].form, ReferenceForm::Bare);
}

#[test]
fn backtick_inside_bare_token_keeps_the_whole_token_unknown() {
    let cell = "prefix`src/a.rs";
    let item = &ReferenceOccurrenceParser::extract("R", cell)[0];
    assert_eq!(item.source, cell);
    assert_eq!(item.kind, CandidateKind::Unknown);
    assert_eq!(item.form, ReferenceForm::Bare);
}

#[test]
fn real_requirement_composites_accept_both_colon_forms_and_reject_invalid_suffixes() {
    let cases = [
        (
            "crates/katana-ui/src/views/panels/editor/text_edit.rs:TextEdit::multiline",
            CandidateKind::FileAndSymbol,
        ),
        (
            "text_edit.rs:TextEdit::multiline",
            CandidateKind::FileAndSymbol,
        ),
        ("file.rs::symbol", CandidateKind::FileAndSymbol),
        ("file.rs:::symbol", CandidateKind::Unknown),
        ("file.rs:", CandidateKind::Unknown),
        ("file.rs:42", CandidateKind::Unknown),
        ("file.rs:???", CandidateKind::Unknown),
    ];
    for (source, expected) in cases {
        let items = ReferenceOccurrenceParser::extract("R", source);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, expected);
        assert_eq!(items[0].source, source);
        assert_eq!(items[0].span, 0..source.len());
        assert_eq!(items[0].content_span, 0..source.len());
    }
}

#[test]
fn explicit_braced_rust_file_paths_accept_only_distinct_relative_members() {
    let source = "`state/{scroll.rs,scroll_sync/mod.rs}`";
    let items = ReferenceOccurrenceParser::extract("R", source);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].source, source);
    assert_eq!(items[0].kind, CandidateKind::File);
    for bad in [
        "`state/{scroll.rs,../mod.rs}`",
        "`state/{scroll.rs,/mod.rs}`",
        "`state/{scroll.rs,scroll.rs}`",
        "`state/{scroll.rs,{nested.rs,other.rs}}`",
        "`state/{scroll.rs,mod.txt}`",
    ] {
        let items = ReferenceOccurrenceParser::extract("R", bad);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, CandidateKind::Unknown);
    }
}
