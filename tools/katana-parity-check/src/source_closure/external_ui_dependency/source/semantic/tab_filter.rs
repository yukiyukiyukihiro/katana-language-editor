use syn::{Expr, ExprStruct, File, ImplItem, Item, Member, Pat, Stmt, spanned::Spanned};

use super::super::super::super::edge_model::ExternalUiDirectSemanticEdge;

use super::{expression_ident, unique_file};

const BUILDER: &str = "src/widgets/text_edit/builder.rs";
const FILTER: &str = "src/data/input/event_filter.rs";
const TAB_FIELD: &str = "EventFilter::tab";

pub(super) fn collect(sources: &[(String, File)]) -> Vec<ExternalUiDirectSemanticEdge> {
    let Some(filter) = unique_file(sources, FILTER).filter(|file| declared_tab_field(file)) else {
        return Vec::new();
    };
    let default = unique_file(sources, BUILDER)
        .and_then(tab_constructor)
        .and_then(|constructor| named_field(constructor, "tab"))
        .map(Spanned::span)
        .map(|span| edge(BUILDER, "TextEdit::multiline", "event_filter_default", span));
    let branch = inherent_method(filter, "EventFilter", "matches")
        .and_then(tab_match_arm)
        .map(|span| {
            edge(
                FILTER,
                "EventFilter::matches",
                "event_filter_key_match",
                span,
            )
        });
    default.into_iter().chain(branch).collect()
}

fn declared_tab_field(file: &File) -> bool {
    let mut definitions = file.items.iter().filter_map(|item| match item {
        Item::Struct(item) if item.ident == "EventFilter" => Some(item),
        _ => None,
    });
    let Some(definition) = definitions.next() else {
        return false;
    };
    let mut fields = definition
        .fields
        .iter()
        .filter(|field| field.ident.as_ref().is_some_and(|name| name == "tab"));
    let field = fields.next();
    definitions.next().is_none() && fields.next().is_none() && field.is_some_and(|field| {
        matches!(&field.ty, syn::Type::Path(path) if path.qself.is_none() && path.path.is_ident("bool"))
    })
}

fn inherent_method<'a>(file: &'a File, owner: &str, name: &str) -> Option<&'a syn::ImplItemFn> {
    let mut methods = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item) if item.trait_.is_none() && owner_type(&item.self_ty, owner) => {
                Some(item)
            }
            _ => None,
        })
        .flat_map(|item| &item.items)
        .filter_map(|item| match item {
            ImplItem::Fn(item)
                if item.sig.ident == name && matches!(item.vis, syn::Visibility::Public(_)) =>
            {
                Some(item)
            }
            _ => None,
        });
    let found = methods.next()?;
    methods.next().is_none().then_some(found)
}

fn owner_type(ty: &syn::Type, owner: &str) -> bool {
    matches!(ty, syn::Type::Path(path) if path.qself.is_none()
        && path.path.leading_colon.is_none() && path.path.segments.len() == 1
        && path.path.segments.first().is_some_and(|segment| segment.ident == owner))
}

pub(in crate::source_closure::external_ui_dependency::source) fn tab_constructor(
    file: &File,
) -> Option<&ExprStruct> {
    let method = inherent_method(file, "TextEdit", "multiline")?;
    let Stmt::Expr(Expr::Struct(builder), None) = method.block.stmts.last()? else {
        return None;
    };
    if !builder.path.is_ident("Self") {
        return None;
    }
    let Expr::Struct(filter) = &named_field(builder, "event_filter")?.expr else {
        return None;
    };
    if !filter.path.is_ident("EventFilter") {
        return None;
    }
    let field = named_field(filter, "tab")?;
    matches!(&field.expr, Expr::Lit(literal) if matches!(&literal.lit, syn::Lit::Bool(value) if !value.value))
        .then_some(filter)
}

fn named_field<'a>(value: &'a ExprStruct, name: &str) -> Option<&'a syn::FieldValue> {
    let mut matches = value
        .fields
        .iter()
        .filter(|field| matches!(&field.member, Member::Named(field) if field == name));
    let field = matches.next()?;
    matches.next().is_none().then_some(field)
}

fn tab_match_arm(method: &syn::ImplItemFn) -> Option<proc_macro2::Span> {
    let Stmt::Expr(Expr::If(gate), None) = method.block.stmts.last()? else {
        return None;
    };
    if !event_key_binding(&gate.cond) {
        return None;
    }
    let Stmt::Expr(Expr::Match(keys), None) = gate.then_branch.stmts.last()? else {
        return None;
    };
    if !expression_ident(&keys.expr, "key") {
        return None;
    }
    let mut matches = keys.arms.iter().filter(|arm| {
        matches!(&arm.pat, Pat::Path(path) if path.qself.is_none() && exact_path(&path.path, ["crate", "Key", "Tab"]))
    });
    let tab = matches.next()?;
    let Expr::Field(field) = tab.body.as_ref() else {
        return None;
    };
    (matches.next().is_none()
        && expression_ident(&field.base, "self")
        && matches!(&field.member, Member::Named(name) if name == "tab"))
    .then(|| tab.span())
}

fn event_key_binding(condition: &Expr) -> bool {
    let Expr::Let(gate) = condition else {
        return false;
    };
    let Pat::Struct(pattern) = gate.pat.as_ref() else {
        return false;
    };
    exact_path(&pattern.path, ["Event", "Key"]) && expression_ident(&gate.expr, "event")
        && pattern.fields.iter().any(|field| matches!(
            (&field.member, field.pat.as_ref()),
            (Member::Named(name), Pat::Ident(binding)) if name == "key" && binding.ident == "key"
                && binding.by_ref.is_none() && binding.mutability.is_none() && binding.subpat.is_none()
        ))
}

fn exact_path<const N: usize>(path: &syn::Path, names: [&str; N]) -> bool {
    path.leading_colon.is_none()
        && path.segments.len() == N
        && path
            .segments
            .iter()
            .zip(names)
            .all(|(segment, name)| segment.ident == name && segment.arguments.is_empty())
}

fn edge(
    path: &str,
    from: &str,
    kind: &str,
    span: proc_macro2::Span,
) -> ExternalUiDirectSemanticEdge {
    ExternalUiDirectSemanticEdge {
        from_symbol: from.into(),
        kind: kind.into(),
        source_file: format!("egui/{path}"),
        span: format!(
            "egui:{path}:{}:{}-{}:{}",
            span.start().line,
            span.start().column,
            span.end().line,
            span.end().column
        ),
        target_symbol: TAB_FIELD.into(),
    }
}

#[cfg(test)]
#[path = "tab_filter_tests.rs"]
mod tests;
