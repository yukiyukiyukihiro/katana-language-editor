use super::super::{
    legacy::ast::Ast,
    model::{NodeKind, ProgramNode},
};
use syn::{spanned::Spanned as _, visit::Visit};

mod expression;
mod visit;

pub(super) struct Tree<'a, 's> {
    ast: &'a Ast<'s>,
    text: &'s str,
    owner: &'static str,
    nodes: Vec<ProgramNode>,
    stack: Vec<usize>,
    error: Option<String>,
}

pub(super) fn collect(
    ast: &Ast<'_>,
    text: &str,
    owner: &'static str,
    body: &syn::Block,
) -> Result<Vec<ProgramNode>, String> {
    let mut tree = Tree {
        ast,
        text,
        owner,
        nodes: Vec::new(),
        stack: Vec::new(),
        error: None,
    };
    tree.visit_block(body);
    if let Some(error) = tree.error {
        return Err(error);
    }
    if tree.nodes.is_empty() || !tree.stack.is_empty() {
        return Err("incomplete source program walk".into());
    }
    Ok(tree.nodes)
}

impl Tree<'_, '_> {
    fn enter(&mut self, span: proc_macro2::Span, kind: NodeKind) {
        match self.ast.site(span, self.owner, "program_node") {
            Ok(site) => {
                let id = self.nodes.len();
                let Some(raw) = self.text.get(site.bytes.start..site.bytes.end) else {
                    self.error = Some("invalid program byte slice".into());
                    self.stack.push(usize::MAX);
                    return;
                };
                let raw = raw.to_owned();
                self.nodes.push(ProgramNode {
                    id,
                    parent: self.stack.last().copied(),
                    kind,
                    locator: crate::source_closure::ast_resolution::span_to_text(&site.path, &span),
                    site,
                    raw,
                    expression: None,
                });
                self.stack.push(id);
            }
            Err(error) => {
                self.error = Some(error);
                self.stack.push(usize::MAX);
            }
        }
    }

    fn expression_kind(&mut self, value: &syn::Expr) {
        match expression::classify(value) {
            Ok(kind) => {
                if let Some(node) = self.nodes.last_mut() {
                    node.expression = Some(kind);
                }
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn role(&mut self, expression: &syn::Expr, kind: NodeKind) {
        self.enter(expression.span(), kind);
        self.visit_expr(expression);
        self.stack.pop();
    }

    fn block_role(&mut self, block: &syn::Block, kind: NodeKind) {
        self.enter(block.span(), kind);
        self.visit_block(block);
        self.stack.pop();
    }
}
