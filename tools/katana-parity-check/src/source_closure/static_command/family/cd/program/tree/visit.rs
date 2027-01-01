use super::{NodeKind, Tree};
use syn::{
    spanned::Spanned as _,
    visit::{self, Visit},
};

impl<'ast> Visit<'ast> for Tree<'_, '_> {
    fn visit_block(&mut self, value: &'ast syn::Block) {
        self.enter(value.span(), NodeKind::Block);
        visit::visit_block(self, value);
        self.stack.pop();
    }

    fn visit_stmt(&mut self, value: &'ast syn::Stmt) {
        self.enter(value.span(), NodeKind::Statement);
        if matches!(value, syn::Stmt::Item(item) if !matches!(item, syn::Item::Use(_) | syn::Item::Const(_)))
        {
            self.error = Some("nested source items are not admitted".into());
        }
        visit::visit_stmt(self, value);
        self.stack.pop();
    }

    fn visit_expr(&mut self, value: &'ast syn::Expr) {
        self.enter(value.span(), NodeKind::Expression);
        self.expression_kind(value);
        visit::visit_expr(self, value);
        self.stack.pop();
    }

    fn visit_pat(&mut self, value: &'ast syn::Pat) {
        self.enter(value.span(), NodeKind::Pattern);
        visit::visit_pat(self, value);
        self.stack.pop();
    }

    fn visit_arm(&mut self, value: &'ast syn::Arm) {
        self.enter(value.span(), NodeKind::MatchArm);
        self.visit_pat(&value.pat);
        self.visit_expr(&value.body);
        self.stack.pop();
    }

    fn visit_pat_guard(&mut self, value: &'ast syn::PatGuard) {
        self.visit_pat(&value.pat);
        self.role(&value.guard, NodeKind::Condition);
    }

    fn visit_local_init(&mut self, value: &'ast syn::LocalInit) {
        self.visit_expr(&value.expr);
        if let Some((_, other)) = &value.diverge {
            self.role(other, NodeKind::Else);
        }
    }

    fn visit_expr_if(&mut self, value: &'ast syn::ExprIf) {
        self.role(&value.cond, NodeKind::Condition);
        self.block_role(&value.then_branch, NodeKind::Then);
        if let Some((_, other)) = &value.else_branch {
            self.role(other, NodeKind::Else);
        }
    }

    fn visit_expr_match(&mut self, value: &'ast syn::ExprMatch) {
        self.role(&value.expr, NodeKind::Scrutinee);
        for arm in &value.arms {
            self.visit_arm(arm);
        }
    }

    fn visit_expr_call(&mut self, value: &'ast syn::ExprCall) {
        self.role(&value.func, NodeKind::Target);
        for arg in &value.args {
            self.role(arg, NodeKind::Argument);
        }
    }

    fn visit_expr_method_call(&mut self, value: &'ast syn::ExprMethodCall) {
        self.role(&value.receiver, NodeKind::Receiver);
        for arg in &value.args {
            self.role(arg, NodeKind::Argument);
        }
    }
}
