use crate::source_closure::{
    edge_model::ClosureEdge,
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};
use proc_macro2::Span;
use std::collections::BTreeMap;
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
};

const PATH: &str = "crates/katana-ui/src/app/action/file_open.rs";

pub(in crate::source_closure::source_reference_closure::branch_links) struct ByteSites {
    sites: BTreeMap<(String, String), SyntaxEvidence>,
    pub(super) source_sha256: String,
}

impl ByteSites {
    #[cfg(test)]
    pub(in crate::source_closure::source_reference_closure::branch_links) fn parse(
        source: &str,
    ) -> Result<Self, String> {
        Self::from_parsed(&super::super::parsed::ParsedSource::parse(source)?)
    }

    pub(in crate::source_closure::source_reference_closure::branch_links) fn from_parsed(
        parsed: &super::super::parsed::ParsedSource<'_>,
    ) -> Result<Self, String> {
        let source = parsed.text();
        let ast = parsed.syntax();
        let text = SourceText::new(source, ast)?;
        let mut visitor = Sites {
            text: &text,
            sites: BTreeMap::new(),
            error: None,
        };
        visitor.visit_file(ast);
        if let Some(error) = visitor.error {
            return Err(error);
        }
        Ok(Self {
            sites: visitor.sites,
            source_sha256: sha256_hex(source.as_bytes()),
        })
    }

    pub(in crate::source_closure::source_reference_closure::branch_links) fn get(
        &self,
        edge: &ClosureEdge,
    ) -> Option<&SyntaxEvidence> {
        if edge.from_file != PATH {
            return None;
        }
        self.sites.get(&(edge.kind.clone(), edge.span.clone()))
    }
}

struct Sites<'a, 's> {
    text: &'a SourceText<'s>,
    sites: BTreeMap<(String, String), SyntaxEvidence>,
    error: Option<String>,
}

impl Sites<'_, '_> {
    fn add(&mut self, kind: &str, span: Span) {
        /* WHY: scopeと同じsyn native座標にのみ照合し、CDの文字columnへ変換しない。 */
        let start = span.start();
        let end = span.end();
        let key = (
            kind.into(),
            format!(
                "katana:{PATH}:{}:{}-{}:{}",
                start.line, start.column, end.line, end.column
            ),
        );
        match self.text.evidence(span) {
            Ok(evidence) => {
                if self.sites.insert(key, evidence).is_some() {
                    self.error = Some("ambiguous branch AST byte site".into());
                }
            }
            Err(error) => self.error = Some(error),
        }
    }
}

impl<'ast> Visit<'ast> for Sites<'_, '_> {
    fn visit_local(&mut self, node: &'ast syn::Local) {
        if let Some(init) = &node.init
            && let Some((_, body)) = &init.diverge
        {
            self.add("let_else", node.pat.span());
            self.add("let_else_body", body.span());
        }
        visit::visit_local(self, node);
    }

    fn visit_arm(&mut self, node: &'ast syn::Arm) {
        self.add("match", node.pat.span());
        self.add("match_body", node.body.span());
        visit::visit_arm(self, node);
    }
    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.add("if", node.cond.span());
        self.add("if_then", node.then_branch.span());
        visit::visit_expr_if(self, node);
    }
    fn visit_expr_return(&mut self, node: &'ast syn::ExprReturn) {
        self.add("return", node.span());
        visit::visit_expr_return(self, node);
    }
    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.add("for", node.expr.span());
        self.add("for_body", node.body.span());
        visit::visit_expr_for_loop(self, node);
    }
}
