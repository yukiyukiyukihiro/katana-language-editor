use syn::spanned::Spanned;
use syn::visit::{self, Visit};

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/mod.rs";

mod composition;
#[cfg(test)]
mod tests;

pub(super) use composition::{TaskToggleRouteDiagnostic, audit};

#[derive(serde::Serialize)]
pub(super) struct RouteSpan {
    distinction: &'static str,
    path: &'static str,
    start_line: usize,
    start_column: usize,
    end_line: usize,
    end_column: usize,
}

fn span(path: &'static str, distinction: &'static str, span: proc_macro2::Span) -> RouteSpan {
    let start = span.start();
    let end = span.end();
    RouteSpan {
        distinction,
        path,
        start_line: start.line,
        start_column: start.column + 1,
        end_line: end.line,
        end_column: end.column + 1,
    }
}

fn matches_tokens(span: proc_macro2::Span, expected: &str) -> bool {
    let actual = span
        .source_text()
        .and_then(|value| value.parse::<proc_macro2::TokenStream>().ok());
    let Ok(expected) = expected.parse::<proc_macro2::TokenStream>() else {
        return false;
    };
    actual.is_some_and(|value| value.to_string() == expected.to_string())
}

fn method<'a>(file: &'a syn::File, name: &str) -> Result<&'a syn::ImplItemFn, String> {
    let methods = file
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
    match methods.as_slice() {
        [method] => Ok(method),
        _ => Err(format!(
            "expected one method {name}, found {}",
            methods.len()
        )),
    }
}

struct ToggleArmFinder {
    matches: Vec<proc_macro2::Span>,
}

impl<'ast> Visit<'ast> for ToggleArmFinder {
    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        if matches_tokens(
            arm.pat.span(),
            "AppAction::ToggleTaskList { global_index, new_state, }",
        ) && matches_tokens(
            arm.body.span(),
            "self.handle_toggle_task_list(global_index, new_state)",
        ) {
            self.matches.push(arm.span());
        }
        visit::visit_arm(self, arm);
    }
}

struct HandlerRoutes {
    active_doc_missing: Vec<proc_macro2::Span>,
    span_missing: Vec<proc_macro2::Span>,
    invalid_range: Vec<proc_macro2::Span>,
    replace_range: Vec<proc_macro2::Span>,
}

impl HandlerRoutes {
    fn new() -> Self {
        Self {
            active_doc_missing: Vec::new(),
            span_missing: Vec::new(),
            invalid_range: Vec::new(),
            replace_range: Vec::new(),
        }
    }
}

impl<'ast> Visit<'ast> for HandlerRoutes {
    fn visit_expr_if(&mut self, branch: &'ast syn::ExprIf) {
        if matches_tokens(
            branch.cond.span(),
            "let Some(doc) = self.state.active_document_mut()",
        ) && branch
            .else_branch
            .as_ref()
            .is_some_and(|(_, expr)| matches_tokens(expr.span(), "{ return; }"))
        {
            self.active_doc_missing.push(branch.span());
        }
        if matches_tokens(
            branch.cond.span(),
            "let Some(span) = spans.get(global_index)",
        ) && branch.else_branch.is_some()
        {
            self.span_missing.push(branch.span());
        }
        if matches_tokens(
            branch.cond.span(),
            "span.start <= span.end && span.end <= doc.buffer.len()",
        ) && branch.else_branch.is_none()
            && matches_tokens(
                branch.then_branch.span(),
                "{ doc.buffer.replace_range(span.clone(), &replacement); doc.is_dirty = true; }",
            )
        {
            self.invalid_range.push(branch.span());
        }
        visit::visit_expr_if(self, branch);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == "replace_range"
            && matches_tokens(
                call.span(),
                "doc.buffer.replace_range(span.clone(), &replacement)",
            )
        {
            self.replace_range.push(call.span());
        }
        visit::visit_expr_method_call(self, call);
    }
}

fn unique_span(
    mut spans: Vec<proc_macro2::Span>,
    label: &str,
) -> Result<proc_macro2::Span, String> {
    if spans.len() != 1 {
        return Err(format!("expected one {label} route, found {}", spans.len()));
    }
    Ok(spans.remove(0))
}

fn verify(dispatch: &str, handler: &str) -> Result<Vec<RouteSpan>, String> {
    let dispatch = syn::parse_file(dispatch).map_err(|error| error.to_string())?;
    let handler = syn::parse_file(handler).map_err(|error| error.to_string())?;
    let mut dispatch_finder = ToggleArmFinder {
        matches: Vec::new(),
    };
    dispatch_finder.visit_file(&dispatch);
    let dispatch_span = unique_span(dispatch_finder.matches, "ToggleTaskList dispatch")?;

    let toggle = method(&handler, "handle_toggle_task_list")?;
    let mut routes = HandlerRoutes::new();
    routes.visit_block(&toggle.block);
    let active_doc_missing = unique_span(routes.active_doc_missing, "active-document missing")?;
    let span_missing = unique_span(routes.span_missing, "task-span missing")?;
    let invalid_range = unique_span(routes.invalid_range, "invalid-range guard")?;
    let replace_range = unique_span(routes.replace_range, "replace_range effect")?;

    Ok(vec![
        span(DISPATCH, "toggle_task_list_dispatch", dispatch_span),
        span(
            HANDLER,
            "active_document_missing_return",
            active_doc_missing,
        ),
        span(HANDLER, "task_span_missing_branch", span_missing),
        span(HANDLER, "invalid_range_guard", invalid_range),
        span(HANDLER, "replace_range_effect", replace_range),
    ])
}
