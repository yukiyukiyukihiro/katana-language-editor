use syn::spanned::Spanned;

const UI: &str = "crates/katana-ui/src/views/modals/search_tabs/md_tab.rs";
const HISTORY: &str = "crates/katana-core/src/search/types.rs";
const WORKSPACE: &str = "crates/katana-core/src/workspace/types.rs";

#[derive(serde::Serialize)]
pub(super) struct WorkspaceSearchRouteDiagnostic {
    requirement_id: &'static str,
    passing_claimed: bool,
    sources: Vec<Source>,
    anchors: Vec<Anchor>,
}

#[derive(serde::Serialize)]
struct Source {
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

use super::route_syntax::{TokenScan, matches_tokens, method};

fn unique(spans: Vec<proc_macro2::Span>, label: &str) -> Result<proc_macro2::Span, String> {
    if spans.len() != 1 {
        return Err(format!(
            "expected one {label} anchor, found {}",
            spans.len()
        ));
    }
    Ok(spans[0])
}

#[derive(Default)]
struct Calls {
    scan: TokenScan,
    search: Vec<proc_macro2::Span>,
    push: Vec<proc_macro2::Span>,
    remove: Vec<proc_macro2::Span>,
}

impl<'ast> syn::visit::Visit<'ast> for Calls {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if self.scan.matches(
            call.func.span(),
            "katana_core::search::WorkspaceSearchOps::search_workspace",
        ) && call
            .args
            .first()
            .is_some_and(|arg| self.scan.matches(arg.span(), "workspace"))
        {
            self.search.push(call.span());
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        match call.method.to_string().as_str() {
            "push_term"
                if self.scan.matches(
                    call.span(),
                    "search.md_history.push_term(search.md_search.query.clone(), MD_SEARCH_HISTORY_LIMIT)",
                ) =>
            {
                self.push.push(call.span())
            }
            "remove_term" if self.scan.matches(call.span(), "search.md_history.remove_term(&term)") => {
                self.remove.push(call.span())
            }
            _ => {}
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

fn verify(ui: &str, workspace: &str) -> Result<Vec<Anchor>, String> {
    let ui_ast = syn::parse_file(ui).map_err(|e| e.to_string())?;
    let workspace_ast = syn::parse_file(workspace).map_err(|e| e.to_string())?;
    let refresh = method(&ui_ast, "refresh_results")?;
    require_workspace_input(refresh)?;
    let (search_call, push_call) = search_history_calls(refresh)?;
    let remove_call = history_remove_call(&ui_ast)?;
    let declaration = workspace_declaration(&workspace_ast)?;
    Ok(vec![
        anchor(UI, "typed_workspace_search_call", search_call),
        anchor(UI, "search_history_push", push_call),
        anchor(UI, "independent_history_remove", remove_call),
        anchor(
            WORKSPACE,
            "auxiliary_workspace_type_declaration",
            declaration,
        ),
    ])
}

fn require_workspace_input(refresh: &syn::ImplItemFn) -> Result<(), String> {
    for input in &refresh.sig.inputs {
        if matches_tokens(
            input.span(),
            "workspace: Option<&katana_core::workspace::Workspace>",
        )? {
            return Ok(());
        }
    }
    Err("refresh_results no longer accepts typed Workspace input".into())
}

fn search_history_calls(
    refresh: &syn::ImplItemFn,
) -> Result<(proc_macro2::Span, proc_macro2::Span), String> {
    let mut calls = Calls::default();
    syn::visit::Visit::visit_block(&mut calls, &refresh.block);
    calls.scan.finish()?;
    let search_call = unique(calls.search, "typed workspace search")?;
    let push_call = unique(calls.push, "search history insertion")?;
    Ok((search_call, push_call))
}

fn history_remove_call(file: &syn::File) -> Result<proc_macro2::Span, String> {
    let mut calls = Calls::default();
    syn::visit::Visit::visit_file(&mut calls, file);
    calls.scan.finish()?;
    unique(calls.remove, "independent search history removal")
}

fn workspace_declaration(file: &syn::File) -> Result<proc_macro2::Span, String> {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "Workspace" => Some(item.span()),
            _ => None,
        })
        .ok_or_else(|| "auxiliary Workspace type declaration missing".into())
}

#[path = "workspace_search_route/audit.rs"]
mod audit_impl;
pub(super) use audit_impl::audit;

#[cfg(test)]
#[path = "workspace_search_route/tests.rs"]
mod tests;
