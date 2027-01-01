use super::super::{render_shape::plain_path, roots::Origins, scope};
use scope::expression_name;

const CONSTRUCTOR: &[&str] = &[
    "crate",
    "search_navigation",
    "rendered_root_tests",
    "support",
    "pass_results",
    "PassResults",
    "default",
];

pub(super) fn binding(local: &syn::Local, mutable: bool) -> Option<String> {
    let syn::Pat::Ident(ident) = &local.pat else {
        return None;
    };
    if !local.attrs.is_empty()
        || !ident.attrs.is_empty()
        || ident.by_ref.is_some()
        || ident.subpat.is_some()
        || ident.mutability.is_some() != mutable
        || local.init.as_ref()?.diverge.is_some()
    {
        return None;
    }
    Some(ident.ident.to_string())
}

pub(super) fn pass_constructor(
    local: &syn::Local,
    scope: &scope::Scope,
    origins: &Origins,
) -> bool {
    let Some(init) = &local.init else {
        return false;
    };
    let syn::Expr::Call(call) = &*init.expr else {
        return false;
    };
    let syn::Expr::Path(path) = &*call.func else {
        return false;
    };
    call.attrs.is_empty()
        && call.args.is_empty()
        && plain_path(path)
        && path
            .path
            .segments
            .first()
            .is_some_and(|part| !scope.binds(&part.ident.to_string()))
        && origins.resolve(&path.path).is_some_and(|parts| {
            parts
                .iter()
                .map(String::as_str)
                .eq(CONSTRUCTOR.iter().copied())
        })
}

pub(super) fn finish(local: &syn::Local, frame: &str, output: &str) -> bool {
    let Some(init) = &local.init else {
        return false;
    };
    let syn::Expr::Try(value) = &*init.expr else {
        return false;
    };
    let syn::Expr::MethodCall(call) = &*value.expr else {
        return false;
    };
    value.attrs.is_empty()
        && call.attrs.is_empty()
        && call.turbofish.is_none()
        && call.method == "finish"
        && expression_name(&call.receiver).as_deref() == Some(frame)
        && call.args.len() == 1
        && call.args.first().is_some_and(|arg| pass_count(arg, output))
}

fn pass_count(expr: &syn::Expr, output: &str) -> bool {
    let syn::Expr::Field(count) = expr else {
        return false;
    };
    let syn::Expr::Field(platform) = &*count.base else {
        return false;
    };
    count.attrs.is_empty()
        && platform.attrs.is_empty()
        && matches!(&count.member, syn::Member::Named(name) if name == "num_completed_passes")
        && matches!(&platform.member, syn::Member::Named(name) if name == "platform_output")
        && expression_name(&platform.base).as_deref() == Some(output)
}
