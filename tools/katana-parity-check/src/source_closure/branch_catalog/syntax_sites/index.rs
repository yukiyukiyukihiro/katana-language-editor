use proc_macro2::Span;
use std::collections::BTreeSet;
use syn::visit::Visit;

use super::SiteVisitor;
use crate::source_closure::{
    ast_scan::VecMacroInput, branch_catalog::source::ParsedSpan, edge_model::ClosureEdge,
    scan_state::ControlFlowKind,
};

#[derive(Clone, Debug, Default)]
pub(crate) struct BranchSyntaxIndex {
    pub(super) sites: Vec<SyntaxSite>,
}

#[derive(Clone, Debug)]
pub(super) struct SyntaxSite {
    pub(super) kind: ControlFlowKind,
    span: (usize, usize, usize, usize),
    symbol: String,
    label: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct SourceSiteKey {
    pub(crate) kind: String,
    pub(crate) span: (usize, usize, usize, usize),
    pub(crate) symbol: String,
    pub(crate) label: Option<String>,
}

impl BranchSyntaxIndex {
    pub(crate) fn from_file(file: &syn::File) -> Result<Self, String> {
        let mut visitor = SiteVisitor {
            index: Self::default(),
            bare_vec_ambiguous: VecMacroInput::file_has_bare_vec_ambiguity(file),
            symbols: Vec::new(),
        };
        visitor.visit_file(file);
        Ok(visitor.index)
    }

    pub(super) fn push(
        &mut self,
        kind: ControlFlowKind,
        span: Span,
        symbol: String,
        label: Option<&str>,
    ) {
        let start = span.start();
        let end = span.end();
        self.sites.push(SyntaxSite {
            kind,
            span: (start.line, start.column, end.line, end.column),
            symbol,
            label: label.map(str::to_owned),
        });
    }

    pub(crate) fn contains(&self, kind: ControlFlowKind, span: &ParsedSpan) -> bool {
        self.sites
            .iter()
            .any(|site| site.kind == kind && site.span == point(span))
    }

    pub(crate) fn source_sites(&self) -> BTreeSet<SourceSiteKey> {
        self.sites
            .iter()
            .map(|site| SourceSiteKey {
                kind: site.kind.as_str().into(),
                span: site.span,
                symbol: site.symbol.clone(),
                label: site.label.clone(),
            })
            .collect()
    }

    pub(crate) fn matches_edge(&self, edge: &ClosureEdge, span: &ParsedSpan) -> bool {
        if edge.to_path.is_some() || edge.lexical_resolution.is_some() {
            return false;
        }
        self.sites.iter().any(|site| {
            Some(site.kind) == ControlFlowKind::parse(&edge.kind)
                && site.span == point(span)
                && site.symbol == edge.from_symbol
                && site.label == edge.to_symbol
        })
    }
}

fn point(span: &ParsedSpan) -> (usize, usize, usize, usize) {
    (
        span.start_line,
        span.start_column,
        span.end_line,
        span.end_column,
    )
}
