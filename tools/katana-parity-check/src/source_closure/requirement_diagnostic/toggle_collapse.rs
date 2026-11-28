use syn::spanned::Spanned;

use super::checkout::read_and_verify;
use crate::source_closure::fingerprint::sha256_hex;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";

mod record;

pub(super) use record::ToggleCollapseDiagnostic;
use record::{FixedSource, RouteSpan};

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

fn matches_tokens(span: proc_macro2::Span, expected: &str) -> bool {
    let actual = span
        .source_text()
        .and_then(|value| value.parse::<proc_macro2::TokenStream>().ok());
    let Ok(expected) = expected.parse::<proc_macro2::TokenStream>() else {
        return false;
    };
    actual.is_some_and(|value| value.to_string() == expected.to_string())
}

pub(in crate::source_closure) fn verify(
    dispatch: &str,
    handler: &str,
) -> Result<Vec<RouteSpan>, String> {
    let dispatch_ast = syn::parse_file(dispatch).map_err(|e| e.to_string())?;
    let handler_ast = syn::parse_file(handler).map_err(|e| e.to_string())?;
    let dispatch_method = method(&dispatch_ast, "dispatch_tertiary")?;
    let toggle = method(&handler_ast, "handle_action_toggle_collapse_tab_group")?;
    let continuation = method(&handler_ast, "apply_collapse_active_doc")?;
    let dispatch_span = verify_dispatch(dispatch_method)?;
    let (toggle_span, save_span) = verify_toggle(toggle)?;
    let continuation_span = verify_continuation(continuation)?;
    Ok(vec![
        span(DISPATCH, "action_dispatch", dispatch_span),
        span(HANDLER, "collapsed_guard", toggle_span),
        span(HANDLER, "active_document_continuation", continuation_span),
        span(HANDLER, "workspace_save", save_span),
    ])
}

pub(in crate::source_closure) fn verify_sdk_route(
    sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
) -> Result<(), String> {
    let read = |path| String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string());
    verify(&read(DISPATCH)?, &read(HANDLER)?)?;
    Ok(())
}

fn verify_dispatch(method: &syn::ImplItemFn) -> Result<proc_macro2::Span, String> {
    let [syn::Stmt::Expr(syn::Expr::Match(action_match), _)] = method.block.stmts.as_slice() else {
        return Err("dispatch is not a single match".into());
    };
    let arms = action_match
        .arms
        .iter()
        .filter(|arm| {
            matches_tokens(
                arm.pat.span(),
                "AppAction::ToggleCollapseTabGroup(group_id)",
            )
        })
        .collect::<Vec<_>>();
    let [arm] = arms.as_slice() else {
        return Err("toggle dispatch is not unique".into());
    };
    if !matches_tokens(
        arm.body.span(),
        "{self.handle_action_toggle_collapse_tab_group(group_id)}",
    ) {
        return Err("toggle dispatch target changed".into());
    }
    Ok(arm.span())
}

fn verify_toggle(
    toggle: &syn::ImplItemFn,
) -> Result<(proc_macro2::Span, proc_macro2::Span), String> {
    let calls = toggle
        .block
        .stmts
        .iter()
        .filter_map(|stmt| match stmt {
            syn::Stmt::Expr(syn::Expr::If(branch), _) => Some(branch),
            _ => None,
        })
        .filter(|branch| matches_tokens(branch.cond.span(), "collapsed"))
        .collect::<Vec<_>>();
    let [branch] = calls.as_slice() else {
        return Err("collapsed guard is not unique".into());
    };
    let save = toggle.block.stmts.last().ok_or("missing workspace save")?;
    if branch.else_branch.is_some()
        || !matches_tokens(
            branch.then_branch.span(),
            "{self.apply_collapse_active_doc(&group_members);}",
        )
        || !matches_tokens(save.span(), "self.save_workspace_state();")
    {
        return Err("collapsed continuation changed".into());
    }
    Ok((branch.span(), save.span()))
}

fn verify_continuation(method: &syn::ImplItemFn) -> Result<proc_macro2::Span, String> {
    let expected = "{
        let active_idx = self.state.document.active_doc_idx.unwrap_or(0);
        let Some(active_doc) = self.state.document.open_documents.get(active_idx) else { return; };
        let path_str = active_doc.path.to_string_lossy().to_string();
        if !group_members.contains(&path_str) { return; }
        let new_idx = self.state.document.open_documents.iter()
            .position(|d| !group_members.contains(&d.path.to_string_lossy().to_string()));
        self.state.document.active_doc_idx = new_idx;
    }";
    if !matches_tokens(method.block.span(), expected) {
        return Err("continuation guards or terminal effect changed".into());
    }
    Ok(method.span())
}

pub(super) fn audit(root: &std::path::Path) -> Result<ToggleCollapseDiagnostic, String> {
    let dispatch = read_and_verify(root, DISPATCH)?;
    let handler = read_and_verify(root, HANDLER)?;
    build_record(&dispatch, &handler)
}

pub(super) fn audit_sdk(
    sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
) -> Result<ToggleCollapseDiagnostic, String> {
    build_record(&sdk.read(DISPATCH)?, &sdk.read(HANDLER)?)
}

pub(super) fn build_record(
    dispatch: &[u8],
    handler: &[u8],
) -> Result<ToggleCollapseDiagnostic, String> {
    let dispatch_text = std::str::from_utf8(dispatch).map_err(|e| e.to_string())?;
    let handler_text = std::str::from_utf8(handler).map_err(|e| e.to_string())?;
    let routes = verify(dispatch_text, handler_text)?;
    Ok(ToggleCollapseDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: vec![
            FixedSource {
                path: DISPATCH,
                sha256: sha256_hex(dispatch),
            },
            FixedSource {
                path: HANDLER,
                sha256: sha256_hex(handler),
            },
        ],
        routes,
    })
}
