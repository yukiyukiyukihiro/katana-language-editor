use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Local, Macro};

use super::super::super::scan_state::ControlFlowKind;
use super::super::macro_recovery;
use super::BranchSyntaxIndex;
use crate::source_closure::ast_scan::VecMacroInput;

pub(super) struct SiteVisitor {
    index: BranchSyntaxIndex,
    bare_vec_ambiguous: bool,
    symbols: Vec<String>,
    error: Option<String>,
}

impl SiteVisitor {
    pub(super) fn collect(file: &syn::File) -> Result<BranchSyntaxIndex, String> {
        let mut visitor = SiteVisitor {
            index: BranchSyntaxIndex::default(),
            bare_vec_ambiguous: VecMacroInput::file_has_bare_vec_ambiguity(file),
            symbols: Vec::new(),
            error: None,
        };
        visitor.visit_file(file);
        if let Some(error) = visitor.error {
            return Err(error);
        }
        Ok(visitor.index)
    }

    fn push(&mut self, kind: ControlFlowKind, span: Span) {
        self.push_label(kind, span, None);
    }

    fn push_label(&mut self, kind: ControlFlowKind, span: Span, label: Option<&str>) {
        let symbol = if self.symbols.is_empty() {
            "crate_file".into()
        } else {
            self.symbols.join("::")
        };
        self.index.push(kind, span, symbol, label);
    }

    fn with_symbol(&mut self, symbol: String, visit: impl FnOnce(&mut Self)) {
        self.symbols.push(symbol);
        visit(self);
        self.symbols.pop();
    }
}

impl<'ast> Visit<'ast> for SiteVisitor {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.with_symbol(node.ident.to_string(), |this| {
            visit::visit_item_mod(this, node)
        });
    }
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.with_symbol(node.ident.to_string(), |this| {
            visit::visit_item_enum(this, node)
        });
    }
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.with_symbol(node.sig.ident.to_string(), |this| {
            visit::visit_item_fn(this, node)
        });
    }
    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.with_symbol(node.ident.to_string(), |this| {
            visit::visit_item_trait(this, node)
        });
    }
    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.with_symbol("impl".into(), |this| visit::visit_item_impl(this, node));
    }
    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        self.with_symbol("use".into(), |this| visit::visit_item_use(this, node));
    }
    fn visit_impl_item(&mut self, node: &'ast syn::ImplItem) {
        if let syn::ImplItem::Fn(function) = node {
            self.with_symbol(function.sig.ident.to_string(), |this| {
                visit::visit_impl_item(this, node)
            });
        } else {
            visit::visit_impl_item(self, node);
        }
    }
    fn visit_attribute(&mut self, node: &'ast Attribute) {
        if let Some(predicate) = super::super::super::ast_resolution::cfg_predicate(node) {
            self.push_label(ControlFlowKind::Cfg, node.span(), Some(&predicate));
        }
        visit::visit_attribute(self, node);
    }

    fn visit_local(&mut self, node: &'ast Local) {
        if let Some(initializer) = &node.init
            && let Some((_, else_branch)) = &initializer.diverge
        {
            self.push(ControlFlowKind::LetElse, node.pat.span());
            self.push(ControlFlowKind::LetElseBody, else_branch.span());
        }
        visit::visit_local(self, node);
    }

    fn visit_expr_struct(&mut self, node: &'ast syn::ExprStruct) {
        if let Some(command) = super::super::super::command_registration::layout_command(node) {
            self.push_label(
                ControlFlowKind::CommandRegistration,
                node.span(),
                Some(command),
            );
        }
        visit::visit_expr_struct(self, node);
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.push(ControlFlowKind::If, node.cond.span());
        self.push(ControlFlowKind::IfThen, node.then_branch.span());
        if let Some((_, otherwise)) = &node.else_branch {
            self.push(ControlFlowKind::IfElse, otherwise.span());
        }
        visit::visit_expr_if(self, node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        for (ordinal, arm) in node.arms.iter().enumerate() {
            let label = format!("match.arm.{ordinal}");
            if let syn::Pat::Guard(guard) = &arm.pat {
                self.push(ControlFlowKind::MatchGuard, guard.guard.span());
                self.push_label(ControlFlowKind::Match, guard.pat.span(), Some(&label));
            } else {
                self.push_label(ControlFlowKind::Match, arm.pat.span(), Some(&label));
            }
            self.push(ControlFlowKind::MatchBody, arm.body.span());
        }
        visit::visit_expr_match(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        match node.op {
            syn::BinOp::And(_) => self.push(ControlFlowKind::LogicalAnd, node.span()),
            syn::BinOp::Or(_) => self.push(ControlFlowKind::LogicalOr, node.span()),
            _ => {}
        }
        visit::visit_expr_binary(self, node);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.push(ControlFlowKind::For, node.expr.span());
        self.push(ControlFlowKind::ForBody, node.body.span());
        visit::visit_expr_for_loop(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.push(ControlFlowKind::While, node.cond.span());
        self.push(ControlFlowKind::WhileBody, node.body.span());
        visit::visit_expr_while(self, node);
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.push(ControlFlowKind::Loop, node.loop_token.span);
        self.push(ControlFlowKind::LoopBody, node.body.span());
        visit::visit_expr_loop(self, node);
    }

    fn visit_expr_return(&mut self, node: &'ast syn::ExprReturn) {
        self.push(ControlFlowKind::Return, node.span());
        visit::visit_expr_return(self, node);
    }

    fn visit_expr_break(&mut self, node: &'ast syn::ExprBreak) {
        self.push(ControlFlowKind::Break, node.span());
        visit::visit_expr_break(self, node);
    }

    fn visit_expr_continue(&mut self, node: &'ast syn::ExprContinue) {
        self.push(ControlFlowKind::Continue, node.span());
        visit::visit_expr_continue(self, node);
    }

    fn visit_expr_try(&mut self, node: &'ast syn::ExprTry) {
        self.push(ControlFlowKind::Try, node.span());
        visit::visit_expr_try(self, node);
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        if let Err(reason) = macro_recovery::visit(node, self.bare_vec_ambiguous, |expr| {
            self.visit_expr(expr);
        }) {
            self.error = Some(reason);
        }
    }
}
