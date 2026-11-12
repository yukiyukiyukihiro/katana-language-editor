use syn::spanned::Spanned;

mod scroll_sync;
mod view_controls;

const STATE: &str = "crates/katana-ui/src/state/document.rs";
const MUTATION: &str = "crates/katana-ui/src/state/app_state_impl.rs";
const REOPEN: &str = "crates/katana-ui/src/app/workspace/open/session.rs";
const RESET: &str = "crates/katana-ui/src/app/workspace/open/handlers.rs";

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct LayoutRouteDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    fixture_is_disk_persistence_proof: bool,
    sources: Vec<FixedSource>,
    anchors: Vec<Anchor>,
    scroll_sync: scroll_sync::ScrollSyncRoute,
    view_controls: view_controls::ViewControlRoutes,
}

#[derive(serde::Serialize)]
struct FixedSource {
    path: &'static str,
    sha256: String,
}

#[derive(serde::Serialize)]
struct Anchor {
    distinction: &'static str,
    path: &'static str,
    start_line: usize,
    start_column: usize,
    end_line: usize,
    end_column: usize,
}

fn anchor(path: &'static str, distinction: &'static str, span: proc_macro2::Span) -> Anchor {
    let start = span.start();
    let end = span.end();
    Anchor {
        distinction,
        path,
        start_line: start.line,
        start_column: start.column + 1,
        end_line: end.line,
        end_column: end.column + 1,
    }
}

fn method<'a>(file: &'a syn::File, name: &str) -> Result<&'a syn::ImplItemFn, String> {
    let found = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) => Some(item),
            _ => None,
        })
        .flat_map(|item| item.items.iter())
        .filter_map(|item| match item {
            syn::ImplItem::Fn(method) if method.sig.ident == name => Some(method),
            _ => None,
        })
        .collect::<Vec<_>>();
    match found.as_slice() {
        [method] => Ok(method),
        _ => Err(format!("expected one method {name}, found {}", found.len())),
    }
}

fn statement(block: &syn::Block, expected: &str) -> Result<proc_macro2::Span, String> {
    let expected = expected
        .parse::<proc_macro2::TokenStream>()
        .map_err(|e| e.to_string())?
        .to_string();
    block
        .stmts
        .iter()
        .find(|stmt| {
            stmt.span()
                .source_text()
                .and_then(|s| s.parse::<proc_macro2::TokenStream>().ok())
                .is_some_and(|tokens| tokens.to_string() == expected)
        })
        .map(Spanned::span)
        .ok_or_else(|| format!("required AST statement missing: {expected}"))
}

fn then_block<'a>(method: &'a syn::ImplItemFn, expected: &str) -> Result<&'a syn::Block, String> {
    let expected = expected
        .parse::<proc_macro2::TokenStream>()
        .map_err(|error| error.to_string())?;
    method
        .block
        .stmts
        .iter()
        .filter_map(|stmt| match stmt {
            syn::Stmt::Expr(syn::Expr::If(branch), _) if branch.else_branch.is_some() => {
                Some(branch)
            }
            _ => None,
        })
        .find(|branch| {
            branch
                .cond
                .span()
                .source_text()
                .and_then(|text| text.parse::<proc_macro2::TokenStream>().ok())
                .is_some_and(|tokens| tokens.to_string() == expected.to_string())
        })
        .map(|branch| &branch.then_branch)
        .ok_or_else(|| format!("required layout condition missing: {expected}"))
}

fn verify(state: &str, mutation: &str, reopen: &str, reset: &str) -> Result<Vec<Anchor>, String> {
    let state = syn::parse_file(state).map_err(|e| e.to_string())?;
    let mutation = syn::parse_file(mutation).map_err(|e| e.to_string())?;
    let reopen = syn::parse_file(reopen).map_err(|e| e.to_string())?;
    let reset = syn::parse_file(reset).map_err(|e| e.to_string())?;
    validate_state_fields(&state)?;
    let layout_mutation = layout_mutation(&mutation)?;
    let session_restore = session_restore(&reopen)?;
    let workspace_reset = workspace_reset(&reset)?;
    Ok(vec![
        anchor(MUTATION, "concrete_layout_state_mutation", layout_mutation),
        anchor(
            REOPEN,
            "same_session_tab_reopen_not_layout_restore",
            session_restore,
        ),
        anchor(RESET, "workspace_change_layout_reset", workspace_reset),
    ])
}

fn validate_state_fields(state: &syn::File) -> Result<(), String> {
    let state_fields = state
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "DocumentState" => Some(item),
            _ => None,
        })
        .flat_map(|item| item.fields.iter())
        .map(|field| field.ident.as_ref().map(ToString::to_string))
        .collect::<Vec<_>>();
    if !state_fields.contains(&Some("tab_view_modes".into()))
        || !state_fields.contains(&Some("tab_split_states".into()))
    {
        return Err("document layout state fields changed".into());
    }
    Ok(())
}

fn layout_mutation(file: &syn::File) -> Result<proc_macro2::Span, String> {
    let method = method(file, "set_active_split_direction")?;
    let branch = then_block(
        method,
        "let Some(t) = self.document.tab_split_states.iter_mut().find(|t| t.path == path)",
    )?;
    statement(branch, "t.state.direction = dir;")
}

fn session_restore(file: &syn::File) -> Result<proc_macro2::Span, String> {
    let method = method(file, "restore_session_tabs")?;
    let branch = then_block(method, "let Some(cache_json) = state_json_opt")?;
    statement(branch, "Self::parse_session_json(app, &cache_json)")
}

fn workspace_reset(file: &syn::File) -> Result<proc_macro2::Span, String> {
    let method = method(file, "finish_open_explorer")?;
    statement(
        &method.block,
        "app.state.document.tab_split_states.clear();",
    )
}

#[path = "layout_route/audit.rs"]
mod audit_impl;

pub(super) fn audit(
    root: &std::path::Path,
    candidates: &super::super::structured_leaf_candidates::StructuredLeafCandidatesReport,
) -> Result<LayoutRouteDiagnostic, String> {
    audit_impl::audit(root, candidates)
}

#[cfg(test)]
#[path = "layout_route/tests.rs"]
mod tests;
