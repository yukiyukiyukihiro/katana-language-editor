use super::super::super::ast_scan::SourceClosureVisitor;
use super::super::super::scan_state::{ControlFlowKind, ScanState};
use super::super::source::ParsedSpan;
use super::BranchSyntaxIndex;

const EVERY_KIND_SOURCE: &str = r#"
#[cfg(target_os = "macos")]
fn run(xs: Vec<i32>, value: Option<i32>, flag: bool) -> Option<i32> {
    if flag && true { return Some(1); } else { value?; }
    if flag || false { (); }
    let Some(item) = value else { return None; };
    match item { 0 if flag => break, _ => continue }
    for x in xs { x; }
    while flag { break; }
    loop { break; }
    Some(item)
}
"#;

const EXPECTED_AST_KINDS: [&str; 21] = [
    "cfg",
    "if",
    "if_then",
    "if_else",
    "match",
    "match_guard",
    "match_body",
    "let_else",
    "let_else_body",
    "logical_and",
    "logical_or",
    "for",
    "for_body",
    "while",
    "while_body",
    "loop",
    "loop_body",
    "return",
    "break",
    "continue",
    "try",
];

fn parsed(source: &str) -> Result<syn::File, String> {
    syn::parse_file(source).map_err(|error| error.to_string())
}

fn span_of(edge: &str) -> Result<ParsedSpan, String> {
    ParsedSpan::parse(edge)
}

#[test]
fn every_ast_kind_matches_the_production_scanners_exact_sites() -> Result<(), String> {
    let (index, state) = production_fixture(EVERY_KIND_SOURCE, "kle-branch-syntax-sites")?;
    assert_production_edges_match_index(&state, &index)?;
    Ok(())
}

fn production_fixture(
    source: &str,
    fixture_name: &str,
) -> Result<(BranchSyntaxIndex, ScanState), String> {
    let file = parsed(source)?;
    let index = BranchSyntaxIndex::from_file(&file)?;
    let root = std::env::temp_dir().join(fixture_name);
    let path = root.join("src/lib.rs");
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(&root, &path, "src/lib.rs", &mut state, &mut discovered)
        .scan_file(&file);
    Ok((index, state))
}

fn assert_production_edges_match_index(
    state: &ScanState,
    index: &BranchSyntaxIndex,
) -> Result<(), String> {
    let mut matched = std::collections::BTreeSet::new();
    for edge in &state.edges {
        let Some(kind) = ControlFlowKind::parse(&edge.kind) else {
            continue;
        };
        let span = span_of(&edge.span)?;
        assert!(
            index.contains(kind, &span),
            "missed {} at {}",
            edge.kind,
            edge.span
        );
        matched.insert(edge.kind.as_str());
    }
    assert_fixture_has_kinds(&matched);
    Ok(())
}

fn assert_fixture_has_kinds(matched: &std::collections::BTreeSet<&str>) {
    for kind in EXPECTED_AST_KINDS {
        assert!(matched.contains(kind), "fixture missed kind {kind}");
    }
}

#[test]
fn exact_kind_and_full_span_are_required() -> Result<(), String> {
    let file = parsed("fn f(x: bool) { if x { (); } }")?;
    let index = BranchSyntaxIndex::from_file(&file)?;
    let root = std::env::temp_dir().join("kle-branch-syntax-exact");
    let path = root.join("src/lib.rs");
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(&root, &path, "src/lib.rs", &mut state, &mut discovered)
        .scan_file(&file);
    let span = span_of(
        &state
            .edges
            .iter()
            .find(|edge| edge.kind == "if")
            .ok_or("production scanner missed if")?
            .span,
    )?;
    assert!(index.contains(ControlFlowKind::If, &span));
    assert!(!index.contains(ControlFlowKind::IfThen, &span));
    let changed = ParsedSpan {
        start_line: span.start_line,
        start_column: span.start_column + 1,
        end_line: span.end_line,
        end_column: span.end_column,
    };
    assert!(!index.contains(ControlFlowKind::If, &changed));
    Ok(())
}

#[test]
fn distinguishes_sibling_sites_on_one_line_and_tracks_unicode_crlf() -> Result<(), String> {
    let source = "fn f(a: bool, b: bool) { if a { (); } if b { (); } }\r\nfn g() { let _é = (); if true { (); } }\r\n";
    let file = parsed(source)?;
    let index = BranchSyntaxIndex::from_file(&file)?;
    let root = std::env::temp_dir().join("kle-branch-syntax-siblings");
    let path = root.join("src/lib.rs");
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(&root, &path, "src/lib.rs", &mut state, &mut discovered)
        .scan_file(&file);
    let mut sites = state.edges.iter().filter(|edge| edge.kind == "if");
    let first = span_of(&sites.next().ok_or("missing first if")?.span)?;
    let second = span_of(&sites.next().ok_or("missing second if")?.span)?;
    assert_ne!(first.start_column, second.start_column);
    assert!(index.contains(ControlFlowKind::If, &first));
    assert!(index.contains(ControlFlowKind::If, &second));
    let third = span_of(&sites.next().ok_or("missing CRLF if")?.span)?;
    assert_eq!(third.start_line, 2);
    assert!(index.contains(ControlFlowKind::If, &third));
    Ok(())
}

#[test]
fn vec_macro_recovery_is_limited_to_supported_unshadowed_syntax() -> Result<(), String> {
    let file = parsed(
        "fn f() { vec![if true { (); }]; ::std::vec![if false { (); }]; vec![if true { (); }; 2]; custom![if true { (); }]; }",
    )?;
    let index = BranchSyntaxIndex::from_file(&file)?;
    let root = std::env::temp_dir().join("kle-branch-syntax-macros");
    let path = root.join("src/lib.rs");
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    SourceClosureVisitor::new(&root, &path, "src/lib.rs", &mut state, &mut discovered)
        .scan_file(&file);
    let production = state.edges.iter().filter(|edge| edge.kind == "if").count();
    assert_eq!(production, 3);
    for edge in state.edges.iter().filter(|edge| edge.kind == "if") {
        assert!(index.contains(ControlFlowKind::If, &span_of(&edge.span)?));
    }

    let shadowed = parsed("use other::vec; fn f() { vec![if true { (); }]; }")?;
    let shadowed_index = BranchSyntaxIndex::from_file(&shadowed)?;
    assert!(shadowed_index.sites.is_empty());

    let bare_shadowed = parsed("macro_rules! vec { () => {} } fn f() { vec![if true { (); }]; }")?;
    let bare_shadowed_index = BranchSyntaxIndex::from_file(&bare_shadowed)?;
    assert!(bare_shadowed_index.sites.is_empty());

    let unknown = parsed("fn f() { custom![if true { (); }]; }")?;
    let unknown_index = BranchSyntaxIndex::from_file(&unknown)?;
    assert!(unknown_index.sites.is_empty());
    Ok(())
}
