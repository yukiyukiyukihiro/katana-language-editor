use syn::spanned::Spanned;

use super::super::Selected;
use super::{fixture::Inputs, pins, projection};

const PREVIEW_GUARD: &str = "!katana_core::workspace::TreeEntry::path_is_html(&path)";
const SEARCH_GUARD: &str = "self.state.search.doc_search_open";
const HANDLER_SOURCE_PREFIX_LINES: usize = 125;
const HANDLER_SOURCE_LINES: usize = 29;

pub(super) fn assert_source_outcomes(
    input: &Inputs,
    selected: &[Selected<'_>],
) -> Result<(), String> {
    let document = input
        .sources
        .iter()
        .find(|(path, _, _)| path == pins::DOCUMENT)
        .ok_or("authenticated handler source missing")?;
    let statements = actual_handler(&document.2)?;
    let branch_ids = [
        actual_branch_id(input, &statements[0])?,
        actual_branch_id(input, &statements[1])?,
    ];
    let [preview, search] = selected else {
        return Err("expected both outcomes".into());
    };
    let mut rows = [row(preview), row(search)];
    assert!(matches_source(&statements, branch_ids, &rows));
    for column in [Column::Branch, Column::Precondition, Column::Effect] {
        swap_column(&mut rows, column);
        assert!(!matches_source(&statements, branch_ids, &rows));
        swap_column(&mut rows, column);
    }
    assert_predicates(&statements)?;
    Ok(())
}

fn assert_predicates(statements: &[SourceOutcome; 2]) -> Result<(), String> {
    let observed = |changed, html, open| -> Result<Vec<bool>, String> {
        statements
            .iter()
            .map(|branch| executes(branch, changed, html, open))
            .collect::<Vec<_>>()
            .into_iter()
            .collect()
    };
    assert_eq!(observed(true, false, true)?, [true, true]);
    assert_eq!(observed(true, true, true)?, [false, true]);
    assert_eq!(observed(true, false, false)?, [true, false]);
    assert_eq!(observed(false, false, true)?, [false, false]);
    Ok(())
}

struct SourceOutcome {
    line: usize,
    guard: String,
    body: String,
}

fn actual_handler(document: &str) -> Result<[SourceOutcome; 2], String> {
    let handler = document
        .lines()
        .skip(HANDLER_SOURCE_PREFIX_LINES)
        .take(HANDLER_SOURCE_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    let function: syn::ImplItemFn = syn::parse_str(&handler).map_err(|e| e.to_string())?;
    assert_eq!(function.sig.ident.to_string(), "handle_update_buffer");
    let [_, revision, early, preview, search, _] = function.block.stmts.as_slice() else {
        return Err("unexpected revision/preview/search statement order".into());
    };
    let revision = excerpt(revision.span())?;
    assert!(revision.contains("let before_revision = doc.revision;"));
    assert!(revision.contains("doc.update_buffer(content.clone());"));
    assert!(revision.contains("doc.revision != before_revision"));
    let early = outcome(early)?;
    assert_eq!(early.line, 136);
    assert_eq!(early.guard, "!changed");
    assert!(early.body.split_whitespace().eq(["{", "return;", "}"]));
    Ok([outcome(preview)?, outcome(search)?])
}

fn outcome(stmt: &syn::Stmt) -> Result<SourceOutcome, String> {
    let line = HANDLER_SOURCE_PREFIX_LINES + stmt.span().start().line;
    let syn::Stmt::Expr(syn::Expr::If(branch), None) = stmt else {
        return Err("outcome must be a standalone if statement".into());
    };
    if branch.else_branch.is_some() {
        return Err("outcomes must not be exclusive".into());
    }
    Ok(SourceOutcome {
        line,
        guard: excerpt(branch.cond.span())?,
        body: excerpt(branch.then_branch.span())?,
    })
}

fn actual_branch_id<'a>(input: &'a Inputs, outcome: &SourceOutcome) -> Result<&'a str, String> {
    let branches = &input.branch_catalog.branches;
    catalog_branch(branches, outcome, "if", &outcome.guard)?;
    let body = catalog_branch(branches, outcome, "if_then", &outcome.body)?;
    reject_guard_exchange(branches, outcome)?;
    Ok(&body.branch_id)
}

fn catalog_branch<'a>(
    branches: &'a [crate::source_closure::model::BranchRecord],
    outcome: &SourceOutcome,
    kind: &str,
    expected: &str,
) -> Result<&'a crate::source_closure::model::BranchRecord, String> {
    let mut branches = branches.iter().filter(|branch| {
        branch.file == pins::DOCUMENT
            && branch.symbol == "impl::handle_update_buffer"
            && branch.kind == kind
            && branch.span.start_line == outcome.line
            && branch.span.end_line == outcome.line + expected.trim().lines().count() - 1
            && branch.condition == expected.trim()
            && branch.source_excerpt_sha256
                == crate::source_closure::fingerprint::sha256_hex(expected.trim().as_bytes())
    });
    let branch = branches
        .next()
        .ok_or("handler AST branch not found in actual catalog")?;
    assert!(branches.next().is_none());
    Ok(branch)
}

fn reject_guard_exchange(
    branches: &[crate::source_closure::model::BranchRecord],
    outcome: &SourceOutcome,
) -> Result<(), String> {
    let guard_id = &catalog_branch(branches, outcome, "if", &outcome.guard)?.branch_id;
    let mut changed = branches.to_vec();
    let guard = changed
        .iter_mut()
        .find(|branch| &branch.branch_id == guard_id)
        .ok_or("guard branch missing from cloned catalog")?;
    guard.condition = "false".into();
    guard.source_excerpt_sha256 = crate::source_closure::fingerprint::sha256_hex(b"false");
    assert!(catalog_branch(&changed, outcome, "if", &outcome.guard).is_err());
    assert!(catalog_branch(&changed, outcome, "if_then", &outcome.body).is_ok());
    Ok(())
}

fn excerpt(span: proc_macro2::Span) -> Result<String, String> {
    span.source_text()
        .ok_or_else(|| "actual handler source span missing".into())
}

fn executes(source: &SourceOutcome, changed: bool, html: bool, open: bool) -> Result<bool, String> {
    match source.guard.as_str() {
        PREVIEW_GUARD => Ok(changed && !html),
        SEARCH_GUARD => Ok(changed && open),
        guard => Err(format!("unexpected handler guard: {guard}")),
    }
}

struct MappingOutcome {
    branch_id: String,
    precondition: String,
    effect: String,
}

fn row(selected: &Selected<'_>) -> MappingOutcome {
    let (preconditions, effect) = projection::presentation(selected);
    MappingOutcome {
        branch_id: selected.candidate.requirement_binding.branch_id.clone(),
        precondition: preconditions[1].clone(),
        effect,
    }
}

fn matches_source(
    source: &[SourceOutcome; 2],
    branch_ids: [&str; 2],
    rows: &[MappingOutcome; 2],
) -> bool {
    source
        .iter()
        .zip(branch_ids)
        .zip(rows)
        .all(|((source, id), row)| {
            id == row.branch_id
                && row.precondition.contains("changed its revision")
                && match source.guard.as_str() {
                    PREVIEW_GUARD => {
                        source.body.contains("resolved_diagram_concurrency")
                            && source.body.contains(
                                "self.full_refresh_preview(&path, &content, true, concurrency);",
                            )
                            && row.precondition.ends_with("its path is not HTML")
                            && row.effect.contains("requests full_refresh_preview")
                    }
                    SEARCH_GUARD => {
                        source
                            .body
                            .contains("self.refresh_doc_search_matches(&content);")
                            && row.precondition.ends_with("document search is open")
                            && row.effect.contains("refreshes document search matches")
                    }
                    _ => false,
                }
        })
}

#[derive(Clone, Copy)]
enum Column {
    Branch,
    Precondition,
    Effect,
}

fn swap_column([preview, search]: &mut [MappingOutcome; 2], column: Column) {
    match column {
        Column::Branch => std::mem::swap(&mut preview.branch_id, &mut search.branch_id),
        Column::Precondition => std::mem::swap(&mut preview.precondition, &mut search.precondition),
        Column::Effect => std::mem::swap(&mut preview.effect, &mut search.effect),
    }
}
