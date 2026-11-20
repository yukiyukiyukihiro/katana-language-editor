use std::collections::HashMap;
use syn::ext::IdentExt;
use syn::parse::Parser;
use syn::visit::Visit;

use super::roots::Origins;

pub(super) const ROOT: &[&str] = &[
    "katana_ui_core",
    "egui",
    "text_command_surface",
    "EguiTextCommandSurfaceHostRoot",
];
pub(super) const CONTEXT: &[&str] = &["egui", "Context"];
pub(super) const NODE: &[&str] = &["egui", "accesskit", "Node"];
pub(super) const TREE: &[&str] = &["egui", "accesskit", "TreeUpdate"];

#[derive(Default)]
pub(super) struct Scope {
    counts: HashMap<String, usize>,
    types: HashMap<String, syn::Type>,
    pub(super) nodes: Vec<String>,
    pub(super) canonical_run: Option<(usize, usize)>,
}

impl Scope {
    pub(super) fn new(signature: &syn::Signature, block: &syn::Block) -> Self {
        let mut scope = Self::default();
        scope.visit_signature(signature);
        scope.visit_block(block);
        for input in &signature.inputs {
            if let syn::FnArg::Typed(argument) = input
                && let syn::Pat::Ident(binding) = &*argument.pat
            {
                scope
                    .types
                    .insert(binding.ident.unraw().to_string(), (*argument.ty).clone());
            }
        }
        scope
    }

    pub(super) fn unique(&self, name: &str) -> bool {
        self.counts.get(name) == Some(&1)
    }

    pub(super) fn count(&self, name: &str) -> usize {
        match self.counts.get(name) {
            Some(count) => *count,
            None => 0,
        }
    }

    pub(super) fn type_for(&self, expr: &syn::Expr) -> Option<&syn::Type> {
        let name = expression_name(expr)?;
        if !self.unique(&name) {
            return None;
        }
        self.types.get(&name)
    }

    pub(super) fn binds(&self, name: &str) -> bool {
        self.counts.contains_key(name)
    }

    pub(super) fn has_type(&self, expr: &syn::Expr, origins: &Origins, ty: &[&str]) -> bool {
        let Some(name) = expression_name(expr) else {
            return false;
        };
        self.unique(&name)
            && self
                .types
                .get(&name)
                .is_some_and(|actual| origins.is_type(actual, ty))
    }

    pub(super) fn is_node(&self, expr: &syn::Expr, origins: &Origins) -> bool {
        self.has_type(expr, origins, NODE)
            || expression_name(expr)
                .is_some_and(|name| self.unique(&name) && self.nodes.contains(&name))
    }
}

impl<'ast> Visit<'ast> for Scope {
    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        *self
            .counts
            .entry(pat.ident.unraw().to_string())
            .or_default() += 1;
        syn::visit::visit_pat_ident(self, pat);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let Some(inner) = macro_scope(mac) else {
            return;
        };
        for (name, count) in inner.counts {
            *self.counts.entry(name).or_default() += count;
        }
    }
}

fn macro_scope(mac: &syn::Macro) -> Option<Scope> {
    let mut inner = Scope::default();
    if mac.path.segments.last()?.ident == "matches" {
        let input = syn::parse2::<super::matches::MatchesInput>(mac.tokens.clone()).ok()?;
        inner.visit_expr(&input.value);
        inner.visit_pat(&input.pattern);
        if let Some(guard) = &input.guard {
            inner.visit_expr(guard);
        }
    } else {
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        let expressions = parser.parse2(mac.tokens.clone()).ok()?;
        for expression in &expressions {
            inner.visit_expr(expression);
        }
    }
    Some(inner)
}

pub(super) fn expression_name(expr: &syn::Expr) -> Option<String> {
    let syn::Expr::Path(path) = expr else {
        return None;
    };
    if path.qself.is_some() || !path.attrs.is_empty() {
        return None;
    }
    path.path.get_ident().map(|ident| ident.unraw().to_string())
}
