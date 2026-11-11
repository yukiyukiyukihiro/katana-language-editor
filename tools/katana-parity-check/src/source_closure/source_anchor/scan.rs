use proc_macro2::Span;
use syn::{File, spanned::Spanned, visit::Visit};

use super::super::ast_scan::VecMacroInput;
use super::model::{AnchorFact, AnchorKind, ScanFacts, UnresolvedSyntax};
use super::owners::impl_owner;
use super::spans::{make_fact, make_unresolved};

#[path = "scan/visitor.rs"]
mod visitor;

pub(super) fn scan_file(source: &str, syntax: &File) -> Result<ScanFacts, String> {
    scan_file_internal(source, syntax, false).map(|(facts, _)| facts)
}

pub(super) fn scan_file_with_typed_context(
    source: &str,
    syntax: &File,
) -> Result<(ScanFacts, Vec<super::typed_context::TypedAnchor>), String> {
    scan_file_internal(source, syntax, true)
}

fn scan_file_internal(
    source: &str,
    syntax: &File,
    typed: bool,
) -> Result<(ScanFacts, Vec<super::typed_context::TypedAnchor>), String> {
    let mut scanner = AnchorScanner {
        source,
        typed: typed
            .then(|| super::typed_context::TypedContext::new(source, syntax))
            .transpose()?,
        owner: Vec::new(),
        anchors: Vec::new(),
        unresolved: Vec::new(),
        span_error: None,
        bare_vec_ambiguous: VecMacroInput::file_has_bare_vec_ambiguity(syntax),
    };
    scanner.visit_file(syntax);
    if let Some(error) = scanner.span_error {
        return Err(error);
    }
    Ok((
        (scanner.anchors, scanner.unresolved),
        scanner.typed.map_or_else(Vec::new, |context| context.facts),
    ))
}

pub(super) struct AnchorScanner<'a> {
    source: &'a str,
    typed: Option<super::typed_context::TypedContext<'a>>,
    owner: Vec<String>,
    anchors: Vec<AnchorFact>,
    unresolved: Vec<UnresolvedSyntax>,
    span_error: Option<String>,
    bare_vec_ambiguous: bool,
}

impl AnchorScanner<'_> {
    fn scan_impl(&mut self, node: &syn::ItemImpl) {
        let owner = match impl_owner(self.source, node) {
            Ok(owner) => owner,
            Err(error) => {
                self.span_error = Some(error);
                return;
            }
        };
        self.with_owner(owner, |this| {
            if !node.generics.params.is_empty() {
                match make_unresolved(
                    this.source,
                    &this.owner,
                    node.span(),
                    "generic impl owner is syntax-only; semantic type identity is unresolved"
                        .into(),
                ) {
                    Ok(record) => this.unresolved.push(record),
                    Err(error) => this.span_error = Some(error),
                }
            }
            syn::visit::visit_item_impl(this, node)
        });
    }

    fn push_anchor(&mut self, kind: AnchorKind, name: String, span: Span) {
        if let Some(typed) = &mut self.typed
            && let Err(error) = typed.anchor(&kind, &name, span)
        {
            self.span_error = Some(error);
            return;
        }
        match make_fact(self.source, &self.owner, kind, name, span) {
            Ok(fact) => self.anchors.push(fact),
            Err(error) => self.span_error = Some(error),
        }
    }

    fn with_owner<T>(&mut self, name: String, visit: impl FnOnce(&mut Self) -> T) -> T {
        self.owner.push(name);
        let result = visit(self);
        self.owner.pop();
        result
    }
}
