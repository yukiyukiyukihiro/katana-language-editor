use syn::spanned::Spanned;

use super::matches_tokens;

pub(super) fn find_statement(
    method: &syn::ImplItemFn,
    expected: &str,
) -> Result<proc_macro2::Span, String> {
    for statement in &method.block.stmts {
        if matches_tokens(statement.span(), expected)? {
            return Ok(statement.span());
        }
    }
    Err(format!("required statement changed: {expected}"))
}

pub(super) fn find_if(
    method: &syn::ImplItemFn,
    condition: &str,
    consequence: &str,
) -> Result<proc_macro2::Span, String> {
    let body = format!("{{{consequence}}}");
    for statement in &method.block.stmts {
        let syn::Stmt::Expr(syn::Expr::If(branch), _) = statement else {
            continue;
        };
        if branch.else_branch.is_none()
            && matches_tokens(branch.cond.span(), condition)?
            && matches_tokens(branch.then_branch.span(), &body)?
        {
            return Ok(branch.span());
        }
    }
    Err(format!("required branch changed: {condition}"))
}
