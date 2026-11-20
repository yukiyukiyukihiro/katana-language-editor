use super::super::super::{render_shape::plain_path, scope::expression_name};
use super::super::TestDriverVisitor;

const EDITOR: &[&str] = &[
    "katana_language_editor_egui",
    "EguiTextCommandSurfaceEditor",
];
const PROVIDER: &[&str] = &["crate", "LeaseProvider"];
const DISPATCH: &[&str] = &[
    "crate",
    "search_navigation",
    "rendered_root_tests",
    "support",
    "transport",
    "Dispatch",
];
const COLLECTOR: &[&str] = &[
    "crate",
    "host_history",
    "owner",
    "tests",
    "root_tests",
    "idle_editor",
    "passes",
    "ClosedPasses",
    "new",
];

pub(super) fn reference(
    visitor: &TestDriverVisitor,
    expression: &syn::Expr,
    expected: &[&str],
    mutable: bool,
) -> bool {
    matches!(visitor.scope.type_for(expression), Some(syn::Type::Reference(reference))
        if reference.mutability.is_some() == mutable && ordinary(visitor, &reference.elem, expected))
}

fn ordinary(visitor: &TestDriverVisitor, ty: &syn::Type, expected: &[&str]) -> bool {
    matches!(ty, syn::Type::Path(path) if path.qself.is_none()
        && path.path.segments.iter().all(|part| matches!(part.arguments, syn::PathArguments::None))
        && visitor.origins.is_type(ty, expected))
}

pub(super) fn editor(visitor: &TestDriverVisitor, expression: &syn::Expr) -> Option<String> {
    let syn::Type::Reference(reference) = visitor.scope.type_for(expression)? else {
        return None;
    };
    reference.mutability?;
    let syn::Type::Path(path) = &*reference.elem else {
        return None;
    };
    if path.qself.is_some() || !visitor.origins.is_type(&reference.elem, EDITOR) {
        return None;
    }
    let mut segments = path.path.segments.iter();
    let last = segments.next_back()?;
    if segments.any(|part| !matches!(part.arguments, syn::PathArguments::None)) {
        return None;
    }
    if !provider(visitor, &last.arguments) {
        return None;
    }
    expression_name(expression)
}

fn provider(visitor: &TestDriverVisitor, arguments: &syn::PathArguments) -> bool {
    let syn::PathArguments::AngleBracketed(arguments) = arguments else {
        return false;
    };
    arguments.args.len() == 1
        && matches!(arguments.args.first(),
        Some(syn::GenericArgument::Type(provider)) if ordinary(visitor, provider, PROVIDER))
}

pub(super) fn dispatch(visitor: &TestDriverVisitor, expression: &syn::Expr) -> bool {
    reference(visitor, expression, DISPATCH, true)
}

pub(super) fn constructor(visitor: &TestDriverVisitor, local: &syn::Local) -> bool {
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
            .is_some_and(|part| !visitor.scope.binds(&part.ident.to_string()))
        && visitor.origins.resolve(&path.path).is_some_and(|parts| {
            parts
                .iter()
                .map(String::as_str)
                .eq(COLLECTOR.iter().copied())
        })
}
