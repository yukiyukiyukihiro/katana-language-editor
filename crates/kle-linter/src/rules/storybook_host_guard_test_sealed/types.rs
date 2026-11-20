use super::{TestDriverVisitor, syntax};

const SESSION: &[&str] = &["katana_language_editor_egui", "BoundInputSession"];
const PROVIDER: &[&str] = &["crate", "LeaseProvider"];

pub(super) fn session(visitor: &TestDriverVisitor, expr: &syn::Expr) -> Option<String> {
    let syn::Type::Reference(reference) = visitor.scope.type_for(expr)? else {
        return None;
    };
    reference.mutability?;
    let syn::Type::Path(path) = &*reference.elem else {
        return None;
    };
    if path.qself.is_some() || !visitor.origins.is_type(&reference.elem, SESSION) {
        return None;
    }
    let mut segments = path.path.segments.iter();
    let last = segments.next_back()?;
    if segments.any(|segment| !matches!(segment.arguments, syn::PathArguments::None)) {
        return None;
    }
    if !provider(visitor, &last.arguments) {
        return None;
    }
    super::super::super::scope::expression_name(expr)
}

fn provider(visitor: &TestDriverVisitor, arguments: &syn::PathArguments) -> bool {
    let syn::PathArguments::AngleBracketed(arguments) = arguments else {
        return false;
    };
    arguments.args.len() == 1
        && matches!(arguments.args.first(),
        Some(syn::GenericArgument::Type(provider)) if ordinary_type(visitor, provider, PROVIDER))
}

pub(super) fn ordinary_type(
    visitor: &TestDriverVisitor,
    ty: &syn::Type,
    expected: &[&str],
) -> bool {
    matches!(ty, syn::Type::Path(path) if path.qself.is_none()
        && path.path.segments.iter().all(|segment| matches!(segment.arguments, syn::PathArguments::None))
        && visitor.origins.is_type(ty, expected))
}

pub(super) fn context(visitor: &TestDriverVisitor, expr: &syn::Expr) -> bool {
    matches!(visitor.scope.type_for(expr), Some(syn::Type::Reference(reference))
        if reference.mutability.is_none()
        && ordinary_type(visitor, &reference.elem, &["egui", "Context"]))
}

pub(super) fn input(visitor: &TestDriverVisitor, expr: &syn::Expr) -> bool {
    visitor
        .scope
        .type_for(expr)
        .is_some_and(|ty| ordinary_type(visitor, ty, &["egui", "RawInput"]))
}

pub(super) fn dispatch(visitor: &TestDriverVisitor, expr: &syn::Expr) -> bool {
    syntax::canonical(
        visitor,
        expr,
        &[
            "crate",
            "search_navigation",
            "rendered_root_tests",
            "support",
            "transport",
            "Dispatch",
        ],
    )
}
