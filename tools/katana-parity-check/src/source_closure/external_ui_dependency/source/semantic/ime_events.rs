use std::collections::BTreeSet;

use syn::{Arm, Expr, ExprMatch, File, Item, Pat, Path, Stmt, spanned::Spanned, visit::Visit};

use super::super::super::super::edge_model::ExternalUiDirectSemanticEdge;

#[path = "ime_registry.rs"]
mod ime_registry;
use ime_registry::{event_has_ime_payload, unique_file, variants};

const BUILDER: &str = "src/widgets/text_edit/builder.rs";
const EVENT: &str = "src/data/input/event.rs";
const IME: &str = "src/data/input/ime_event.rs";
const EVENT_BINDING: &str = "ime_event";

pub(super) fn collect(sources: &[(String, File)]) -> Vec<ExternalUiDirectSemanticEdge> {
    collect_verified(sources).unwrap_or_default()
}

fn collect_verified(sources: &[(String, File)]) -> Option<Vec<ExternalUiDirectSemanticEdge>> {
    let event = unique_file(sources, EVENT)?;
    let ime = unique_file(sources, IME)?;
    let builder = unique_file(sources, BUILDER)?;
    let ime_variants = variants(ime, "ImeEvent")?;
    if !event_has_ime_payload(event) {
        return None;
    }
    let mut functions = builder.items.iter().filter_map(|item| match item {
        Item::Fn(function) if function.sig.ident == "events" => Some(function),
        _ => None,
    });
    let function = functions.next()?;
    if functions.next().is_some() {
        return None;
    }
    let mut match_arms = OwnerArms::default();
    match_arms.visit_block(&function.block);
    let [owner] = match_arms.arms.as_slice() else {
        return None;
    };
    let variants = ime_match(owner)?;
    Some(make_edges(owner, variants, &ime_variants))
}

#[derive(Default)]
struct OwnerArms<'ast> {
    arms: Vec<&'ast Arm>,
}

impl<'ast> Visit<'ast> for OwnerArms<'ast> {
    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        if expression_ident(&node.expr, "event") {
            self.arms
                .extend(node.arms.iter().filter(|arm| owns_ime(arm)));
        }
        syn::visit::visit_expr_match(self, node);
    }

    fn visit_item(&mut self, _node: &'ast Item) {}

    fn visit_expr_closure(&mut self, _node: &'ast syn::ExprClosure) {}
}

fn owns_ime(arm: &Arm) -> bool {
    let Pat::Guard(guard) = &arm.pat else {
        return false;
    };
    let Pat::TupleStruct(pattern) = guard.pat.as_ref() else {
        return false;
    };
    let mut elements = pattern.elems.iter();
    matches!(elements.next(), Some(Pat::Ident(binding)) if binding.ident == EVENT_BINDING
        && binding.by_ref.is_none() && binding.mutability.is_none() && binding.subpat.is_none())
        && elements.next().is_none()
        && two_part(&pattern.path, "Event").as_deref() == Some("Ime")
        && expression_ident(&guard.guard, "owns_ime_events")
}

fn ime_match(owner: &Arm) -> Option<&ExprMatch> {
    let Expr::Block(block) = owner.body.as_ref() else {
        return None;
    };
    let Stmt::Expr(Expr::Match(node), None) = block.block.stmts.last()? else {
        return None;
    };
    expression_ident(&node.expr, EVENT_BINDING).then_some(node)
}

fn expression_ident(expr: &Expr, name: &str) -> bool {
    matches!(expr, Expr::Path(path) if path.qself.is_none() && path.path.is_ident(name))
}

fn two_part(path: &Path, owner: &str) -> Option<String> {
    let mut segments = path.segments.iter();
    let first = segments.next()?;
    let second = segments.next()?;
    (first.ident == owner
        && path.leading_colon.is_none()
        && segments.next().is_none()
        && first.arguments.is_empty()
        && second.arguments.is_empty())
    .then(|| second.ident.to_string())
}

fn ime_variant(pattern: &Pat) -> Option<String> {
    let path = match pattern {
        Pat::Path(pattern) => &pattern.path,
        Pat::Struct(pattern) => &pattern.path,
        Pat::TupleStruct(pattern) => &pattern.path,
        _ => return None,
    };
    two_part(path, "ImeEvent")
}

fn arm_variants(pattern: &Pat) -> Vec<String> {
    match pattern {
        Pat::Guard(pattern) => arm_variants(&pattern.pat),
        Pat::Or(pattern) => pattern.cases.iter().flat_map(arm_variants).collect(),
        _ => ime_variant(pattern).into_iter().collect(),
    }
}

fn make_edges(
    owner: &Arm,
    variants: &ExprMatch,
    declared: &BTreeSet<String>,
) -> Vec<ExternalUiDirectSemanticEdge> {
    let mut edges = vec![edge(owner.span(), "ime_owner_match", "Event::Ime".into())];
    for arm in &variants.arms {
        edges.extend(
            arm_variants(&arm.pat)
                .into_iter()
                .filter(|name| declared.contains(name))
                .map(|name| edge(arm.span(), "ime_variant_match", format!("ImeEvent::{name}"))),
        );
    }
    edges
}

fn edge(
    span: proc_macro2::Span,
    kind: &str,
    target_symbol: String,
) -> ExternalUiDirectSemanticEdge {
    ExternalUiDirectSemanticEdge {
        from_symbol: "events".into(),
        kind: kind.into(),
        source_file: format!("egui/{BUILDER}"),
        span: format!(
            "egui:{BUILDER}:{}:{}-{}:{}",
            span.start().line,
            span.start().column,
            span.end().line,
            span.end().column
        ),
        target_symbol,
    }
}

#[cfg(test)]
#[path = "ime_events_tests.rs"]
mod tests;
