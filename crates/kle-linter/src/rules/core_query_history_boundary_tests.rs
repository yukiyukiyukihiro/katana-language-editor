use std::path::Path;

use super::{Visitor, is_neutral_semantic};
use crate::diagnostics::Violation;
use syn::visit::Visit;

fn lint(path: &str, source: &str) -> Result<Vec<Violation>, syn::Error> {
    let syntax = syn::parse_file(source)?;
    let mut visitor = Visitor {
        file: path.into(),
        violations: Vec::new(),
        std_aliases: super::io_boundary::StdAliasScopes::default(),
        semantic: is_neutral_semantic(Path::new(path)),
    };
    visitor.visit_file(&syntax);
    Ok(visitor.violations)
}

#[test]
fn query_history_cannot_own_retained_input_popup_or_focus_state() -> Result<(), syn::Error> {
    let rejected = [
        "struct QueryHistory { keyboard_index: usize }",
        "struct QueryHistory { focused: bool }",
        "struct QueryHistory { hovered_term: usize }",
        "struct QueryHistory { popup_open: bool }",
        "struct QueryHistory { has_focus: bool }",
        "fn focus_requested() {}",
        "fn focus_retained() {}",
        "fn focus_return_requested() {}",
    ];
    for root in ["editing", "markdown", "search"] {
        let path = format!("crates/katana-language-editor/src/{root}/query_history.rs");
        for source in rejected {
            assert!(
                !lint(&path, source)?.is_empty(),
                "accepted: {path}: {source}"
            );
        }
    }
    Ok(())
}

#[test]
fn query_terms_and_logical_selection_focus_remain_semantic_data() -> Result<(), syn::Error> {
    let source = concat!(
        "struct QueryHistory { terms: Vec<String> } ",
        "struct ByteSelection { anchor: usize, focus: usize } ",
        "impl ByteSelection { fn focus(&self) -> usize { self.focus } } ",
        "fn remember(history: &mut QueryHistory, term: &str) { ",
        "let words = [\"keyboard\", \"popup\", \"focused\"]; ",
        "history.terms.push(term.to_owned()); }"
    );
    for root in ["editing", "markdown", "search"] {
        let path = format!("crates/katana-language-editor/src/{root}/query_history.rs");
        assert!(lint(&path, source)?.is_empty(), "rejected: {path}");
    }
    Ok(())
}
