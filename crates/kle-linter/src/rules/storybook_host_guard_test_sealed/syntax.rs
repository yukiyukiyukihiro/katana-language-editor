use super::super::super::{render_shape::plain_path, scope::expression_name};
use super::{TestDriverVisitor, lifecycle};

pub(super) fn local(statement: &syn::Stmt) -> Option<&syn::Local> {
    match statement {
        syn::Stmt::Local(local) if local.attrs.is_empty() => Some(local),
        _ => None,
    }
}

pub(super) fn value(statement: &syn::Stmt) -> Option<&syn::Expr> {
    let init = local(statement)?.init.as_ref()?;
    init.diverge.is_none().then_some(init.expr.as_ref())
}

pub(super) fn binding(statement: &syn::Stmt, mutable: bool) -> Option<String> {
    lifecycle::binding(local(statement)?, mutable)
}

pub(super) fn tuple(statement: &syn::Stmt) -> Option<Vec<String>> {
    let syn::Pat::Tuple(tuple) = &local(statement)?.pat else {
        return None;
    };
    if !tuple.attrs.is_empty() {
        return None;
    }
    tuple
        .elems
        .iter()
        .map(|pat| match pat {
            syn::Pat::Ident(pat)
                if pat.attrs.is_empty()
                    && pat.mutability.is_none()
                    && pat.by_ref.is_none()
                    && pat.subpat.is_none() =>
            {
                Some(pat.ident.to_string())
            }
            syn::Pat::Wild(pat) if pat.attrs.is_empty() => Some("_".into()),
            _ => None,
        })
        .collect()
}

pub(super) fn expression(statement: &syn::Stmt, semi: bool) -> Option<&syn::Expr> {
    match statement {
        syn::Stmt::Expr(expr, token) if token.is_some() == semi => Some(expr),
        _ => None,
    }
}

pub(super) fn method<'a>(
    expr: &'a syn::Expr,
    name: &str,
    count: usize,
) -> Option<&'a syn::ExprMethodCall> {
    let syn::Expr::MethodCall(call) = expr else {
        return None;
    };
    (call.method == name
        && call.attrs.is_empty()
        && call.turbofish.is_none()
        && call.args.len() == count)
        .then_some(call)
}

pub(super) fn fallible(expr: &syn::Expr) -> Option<&syn::Expr> {
    let syn::Expr::Try(value) = expr else {
        return None;
    };
    if !value.attrs.is_empty() {
        return None;
    }
    if let Some(map) = method(&value.expr, "map_err", 1) {
        return named(map.args.first()?, "debug_error").then_some(map.receiver.as_ref());
    }
    Some(value.expr.as_ref())
}

pub(super) fn named(expr: &syn::Expr, name: &str) -> bool {
    expression_name(expr).as_deref() == Some(name)
}

pub(super) fn borrow(expr: &syn::Expr, name: &str) -> bool {
    matches!(expr, syn::Expr::Reference(value) if value.attrs.is_empty()
        && value.mutability.is_some() && named(&value.expr, name))
}

pub(super) fn receiver(expr: &syn::Expr, methods: &[&str]) -> Option<String> {
    let mut current = expr;
    for name in methods.iter().rev() {
        current = &method(current, name, 0)?.receiver;
    }
    expression_name(current)
}

pub(super) fn canonical(visitor: &TestDriverVisitor, expr: &syn::Expr, expected: &[&str]) -> bool {
    let syn::Expr::Path(path) = expr else {
        return false;
    };
    plain_path(path)
        && path
            .path
            .segments
            .first()
            .is_some_and(|part| !visitor.scope.binds(&part.ident.to_string()))
        && visitor.origins.resolve(&path.path).is_some_and(|parts| {
            parts
                .iter()
                .map(String::as_str)
                .eq(expected.iter().copied())
        })
}

pub(super) fn unique(visitor: &TestDriverVisitor, names: &[&str]) -> bool {
    let distinct = names
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    distinct.len() == names.len() && names.iter().all(|name| visitor.scope.unique(name))
}
