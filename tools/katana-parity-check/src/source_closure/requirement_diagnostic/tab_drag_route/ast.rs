use syn::spanned::Spanned;

use super::matches_tokens;

pub(super) fn method<'a>(file: &'a syn::File, name: &str) -> Result<&'a syn::ImplItemFn, String> {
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

pub(super) fn find_statement(
    method: &syn::ImplItemFn,
    expected: &str,
) -> Result<proc_macro2::Span, String> {
    method
        .block
        .stmts
        .iter()
        .find(|statement| matches_tokens(statement.span(), expected))
        .map(Spanned::span)
        .ok_or_else(|| format!("required statement changed: {expected}"))
}

pub(super) fn find_if(
    method: &syn::ImplItemFn,
    condition: &str,
    consequence: &str,
) -> Result<proc_macro2::Span, String> {
    method
        .block
        .stmts
        .iter()
        .filter_map(|statement| match statement {
            syn::Stmt::Expr(syn::Expr::If(branch), _) => Some(branch),
            _ => None,
        })
        .find(|branch| {
            matches_tokens(branch.cond.span(), condition)
                && branch.else_branch.is_none()
                && matches_tokens(branch.then_branch.span(), &format!("{{{consequence}}}"))
        })
        .map(Spanned::span)
        .ok_or_else(|| format!("required branch changed: {condition}"))
}
