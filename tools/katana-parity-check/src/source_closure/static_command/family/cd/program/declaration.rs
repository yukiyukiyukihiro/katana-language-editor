use super::super::{
    legacy::{
        ast::{Ast, checked_tokens, only},
        model::FixedAstSite,
    },
    specs::ProgramSpec,
};
use crate::source_closure::{
    requirement_diagnostic::file_command_route::inventory::syntax::unique_impl_method,
    requirement_reference_catalog::model::ImplContext, source_anchor::typed_context::TypedAnchor,
};
use syn::{Item, spanned::Spanned as _};

pub(super) struct Declaration<'a> {
    pub(super) span: proc_macro2::Span,
    pub(super) signature: &'a syn::Signature,
    pub(super) visibility: &'a syn::Visibility,
    pub(super) attrs: &'a [syn::Attribute],
    pub(super) body: &'a syn::Block,
}

pub(super) fn find<'a>(ast: &'a Ast<'_>, spec: &ProgramSpec) -> Result<Declaration<'a>, String> {
    if spec.id == "ui_root" {
        return find_ui(ast);
    }
    if spec.owner.is_empty() {
        return find_free(ast, spec);
    }
    let value = unique_impl_method(&ast.file, spec.owner, spec.implementation, spec.method)?;
    value
        .modifiers
        .require_empty()
        .map_err(|error| error.to_string())?;
    Ok(Declaration {
        span: value.span(),
        signature: &value.sig,
        visibility: &value.vis,
        attrs: &value.attrs,
        body: &value.block,
    })
}

fn find_ui<'a>(ast: &'a Ast<'_>) -> Result<Declaration<'a>, String> {
    let methods = ast
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(value) => Some(&value.items),
            _ => None,
        })
        .flatten()
        .filter_map(|item| match item {
            syn::ImplItem::Fn(value) if value.sig.ident == "ui" => Some(value),
            _ => None,
        })
        .collect();
    let value = only(methods, "eframe::App::ui")?;
    value
        .modifiers
        .require_empty()
        .map_err(|error| error.to_string())?;
    Ok(Declaration {
        span: value.span(),
        signature: &value.sig,
        visibility: &value.vis,
        attrs: &value.attrs,
        body: &value.block,
    })
}

fn find_free<'a>(ast: &'a Ast<'_>, spec: &ProgramSpec) -> Result<Declaration<'a>, String> {
    let functions = ast
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(value) if value.sig.ident == spec.method => Some(value),
            _ => None,
        })
        .collect();
    let value = only(functions, spec.method)?;
    value
        .modifiers
        .require_empty()
        .map_err(|error| error.to_string())?;
    Ok(Declaration {
        span: value.span(),
        signature: &value.sig,
        visibility: &value.vis,
        attrs: &value.attrs,
        body: &value.block,
    })
}

pub(super) fn verify(
    ast: &Ast<'_>,
    value: &Declaration<'_>,
    spec: &ProgramSpec,
) -> Result<(), String> {
    ast.check(value.signature.span(), spec.signature, spec.id)?;
    if spec.visibility.is_empty() {
        if !matches!(value.visibility, syn::Visibility::Inherited) {
            return Err(format!("unexpected visibility: {}", spec.id));
        }
    } else {
        ast.check(value.visibility.span(), spec.visibility, spec.id)?;
    }
    match (spec.id, value.attrs) {
        ("primary", [attribute]) => ast.check(
            attribute.span(),
            "#[allow(clippy::too_many_lines)]",
            "fixed original attribute",
        ),
        ("frame", [attribute]) => ast.check(
            attribute.span(),
            "/// Per-frame state updates and rendering prerequisites.",
            "fixed original documentation",
        ),
        (_, []) => Ok(()),
        _ => Err(format!("conditional or opaque declaration: {}", spec.id)),
    }
}

pub(super) fn typed_owner(
    facts: Vec<TypedAnchor>,
    method: &FixedAstSite,
    spec: &ProgramSpec,
) -> Result<TypedAnchor, String> {
    let matches = facts
        .into_iter()
        .filter(|fact| {
            fact.name == spec.method
                && fact.kind == "function_declaration"
                && fact.syntax.span == method.bytes
        })
        .collect();
    let fact = only(matches, spec.id)?;
    match (&fact.impl_context, spec.owner.is_empty()) {
        (None, true) => Ok(fact),
        (Some(context), false) => {
            verify_impl(context, spec)?;
            Ok(fact)
        }
        _ => Err(format!("foreign typed owner: {}", spec.id)),
    }
}

fn verify_impl(context: &ImplContext, spec: &ProgramSpec) -> Result<(), String> {
    let implementation: syn::ItemImpl =
        syn::parse_str(&context.evidence.raw).map_err(|error| error.to_string())?;
    implementation
        .modifiers
        .require_empty()
        .map_err(|error| error.to_string())?;
    if !implementation.attrs.is_empty() || implementation.unsafety.is_some() {
        return Err(format!("conditional or unsafe implementation: {}", spec.id));
    }
    checked_tokens(&context.self_type.raw, spec.owner, spec.id)?;
    if context.negative
        || context.generics.is_some()
        || context.where_clause.is_some()
        || context.trait_path.as_ref().map(|value| value.raw.as_str()) != spec.implementation
    {
        return Err(format!("foreign or generic implementation: {}", spec.id));
    }
    Ok(())
}
