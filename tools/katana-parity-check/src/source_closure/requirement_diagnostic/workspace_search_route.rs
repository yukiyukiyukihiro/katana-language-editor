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

fn token_span(span: proc_macro2::Span, expected: &str) -> bool {
    span.source_text()
        .and_then(|text| text.parse::<proc_macro2::TokenStream>().ok())
        .zip(expected.parse::<proc_macro2::TokenStream>().ok())
        .is_some_and(|(actual, expected)| actual.to_string() == expected.to_string())
}

fn unique(spans: Vec<proc_macro2::Span>, label: &str) -> Result<proc_macro2::Span, String> {
    if spans.len() != 1 {
        return Err(format!(
            "expected one {label} anchor, found {}",
            spans.len()
        ));
    }
    Ok(spans[0])
}

struct Calls {
    search: Vec<proc_macro2::Span>,
    push: Vec<proc_macro2::Span>,
    remove: Vec<proc_macro2::Span>,
}

impl<'ast> syn::visit::Visit<'ast> for Calls {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if token_span(
            call.func.span(),
            "katana_core::search::WorkspaceSearchOps::search_workspace",
        ) && call
            .args
            .first()
            .is_some_and(|arg| token_span(arg.span(), "workspace"))
        {
            self.search.push(call.span());
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        match call.method.to_string().as_str() {
            "push_term"
                if token_span(
                    call.span(),
                    "search.md_history.push_term(search.md_search.query.clone(), MD_SEARCH_HISTORY_LIMIT)",
                ) =>
            {
                self.push.push(call.span())
            }
            "remove_term" if token_span(call.span(), "search.md_history.remove_term(&term)") => {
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
    let refresh = refresh_method(&ui_ast)?;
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

fn refresh_method(file: &syn::File) -> Result<&syn::ImplItemFn, String> {
    let refresh = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) => Some(item),
            _ => None,
        })
        .flat_map(|item| item.items.iter())
        .filter_map(|item| match item {
            syn::ImplItem::Fn(method) if method.sig.ident == "refresh_results" => Some(method),
            _ => None,
        })
        .collect::<Vec<_>>();
    match refresh.as_slice() {
        [method] => Ok(method),
        _ => Err(format!(
            "expected one refresh_results, found {}",
            refresh.len()
        )),
    }
}

fn require_workspace_input(refresh: &syn::ImplItemFn) -> Result<(), String> {
    if !refresh.sig.inputs.iter().any(|input| {
        token_span(
            input.span(),
            "workspace: Option<&katana_core::workspace::Workspace>",
        )
    }) {
        return Err("refresh_results no longer accepts typed Workspace input".into());
    }
    Ok(())
}

fn search_history_calls(
    refresh: &syn::ImplItemFn,
) -> Result<(proc_macro2::Span, proc_macro2::Span), String> {
    let mut calls = Calls {
        search: Vec::new(),
        push: Vec::new(),
        remove: Vec::new(),
    };
    syn::visit::Visit::visit_block(&mut calls, &refresh.block);
    let search_call = unique(calls.search, "typed workspace search")?;
    let push_call = unique(calls.push, "search history insertion")?;
    Ok((search_call, push_call))
}

fn history_remove_call(file: &syn::File) -> Result<proc_macro2::Span, String> {
    let mut calls = Calls {
        search: Vec::new(),
        push: Vec::new(),
        remove: Vec::new(),
    };
    syn::visit::Visit::visit_file(&mut calls, file);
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
