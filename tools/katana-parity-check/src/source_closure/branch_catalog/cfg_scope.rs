use proc_macro2::{LineColumn, Span};
use syn::{Attribute, spanned::Spanned, visit::Visit};

use super::source::ParsedSpan;

#[derive(Clone, Debug)]
pub(super) struct CfgGuard {
    pub(super) predicate: String,
    pub(super) attribute_span: Span,
    owner_span: Span,
}

pub(super) struct CfgScopeIndex {
    guards: Vec<CfgGuard>,
    syntax: super::syntax_sites::BranchSyntaxIndex,
}

impl CfgScopeIndex {
    pub(super) fn source_sites(
        &self,
    ) -> std::collections::BTreeSet<super::syntax_sites::SourceSiteKey> {
        self.syntax.source_sites()
    }

    pub(super) fn parse(source: &str) -> Result<Self, String> {
        let syntax = syn::parse_file(source)
            .map_err(|error| format!("cannot parse cfg owner scopes: {error}"))?;
        let mut visitor = ScopeVisitor {
            bare_vec_ambiguous:
                crate::source_closure::ast_scan::VecMacroInput::file_has_bare_vec_ambiguity(&syntax),
            ..Default::default()
        };
        visitor.visit_file(&syntax);
        if let Some(error) = visitor.error {
            return Err(error);
        }
        Ok(Self {
            guards: visitor.guards,
            syntax: super::syntax_sites::BranchSyntaxIndex::from_file(&syntax)?,
        })
    }

    pub(super) fn contains_site(
        &self,
        kind: crate::source_closure::scan_state::ControlFlowKind,
        span: &ParsedSpan,
    ) -> bool {
        self.syntax.contains(kind, span)
    }

    pub(super) fn matches_source_edge(
        &self,
        edge: &crate::source_closure::edge_model::ClosureEdge,
        span: &ParsedSpan,
    ) -> bool {
        self.syntax.matches_edge(edge, span)
    }

    pub(super) fn enclosing(&self, branch: &ParsedSpan) -> Vec<&CfgGuard> {
        let start = LineColumn {
            line: branch.start_line,
            column: branch.start_column,
        };
        let end = LineColumn {
            line: branch.end_line,
            column: branch.end_column,
        };
        self.guards
            .iter()
            .filter(|guard| guard.owner_span.start() <= start && end <= guard.owner_span.end())
            .collect()
    }
}

#[derive(Default)]
struct ScopeVisitor {
    owners: Vec<Span>,
    guards: Vec<CfgGuard>,
    error: Option<String>,
    bare_vec_ambiguous: bool,
}

macro_rules! owner_visit {
    ($method:ident, $node:ty) => {
        fn $method(&mut self, node: &'ast $node) {
            self.owners.push(node.span());
            syn::visit::$method(self, node);
            self.owners.pop();
        }
    };
}

impl<'ast> Visit<'ast> for ScopeVisitor {
    owner_visit!(visit_file, syn::File);
    owner_visit!(visit_item, syn::Item);
    owner_visit!(visit_impl_item, syn::ImplItem);
    owner_visit!(visit_trait_item, syn::TraitItem);
    owner_visit!(visit_foreign_item, syn::ForeignItem);
    owner_visit!(visit_expr, syn::Expr);
    owner_visit!(visit_local, syn::Local);
    owner_visit!(visit_arm, syn::Arm);
    owner_visit!(visit_field, syn::Field);
    owner_visit!(visit_variant, syn::Variant);
    owner_visit!(visit_generic_param, syn::GenericParam);

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Err(reason) = super::macro_recovery::visit(node, self.bare_vec_ambiguous, |expr| {
            self.visit_expr(expr);
        }) {
            self.error = Some(reason);
        }
    }

    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if !attribute.path().is_ident("cfg") && !attribute.path().is_ident("cfg_attr") {
            return;
        }
        let predicate =
            match crate::source_closure::operational_cfg::normalized_condition(attribute) {
                Ok(predicate) => predicate,
                Err(error) => {
                    self.error = Some(error);
                    return;
                }
            };
        self.record_attribute_scope(attribute, predicate);
        /* WHY: 属性引数のtokensを別ownerのRust構文として解釈するとguardが漏れる。 */
    }
}

impl ScopeVisitor {
    fn record_attribute_scope(&mut self, attribute: &Attribute, predicate: String) {
        if attribute.path().is_ident("cfg_attr") {
            match conditional_exclusion(&attribute.meta) {
                Ok(true) => {
                    self.error =
                        Some("conditional cfg_attr exclusion requires scope evidence".into());
                }
                Err(error) => self.error = Some(error),
                Ok(false) => {}
            }
            return;
        }
        match self.owners.last() {
            Some(owner) => self.guards.push(CfgGuard {
                predicate,
                attribute_span: attribute.span(),
                owner_span: *owner,
            }),
            _ => self.error = Some("cfg attribute has no AST owner/predicate".into()),
        }
    }
}

fn conditional_exclusion(meta: &syn::Meta) -> Result<bool, String> {
    if meta.path().is_ident("cfg") {
        return Ok(true);
    }
    if !meta.path().is_ident("cfg_attr") {
        return Ok(false);
    }
    let syn::Meta::List(list) = meta else {
        return Err("cfg_attr is missing its arguments".into());
    };
    let arguments = list
        .parse_args_with(syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated)
        .map_err(|error| format!("cannot parse conditional cfg scope: {error}"))?;
    if arguments.len() < 2 {
        return Err("cfg_attr needs a condition and attribute".into());
    }
    for attribute in arguments.iter().skip(1) {
        if conditional_exclusion(attribute)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "cfg_scope_tests.rs"]
mod tests;
