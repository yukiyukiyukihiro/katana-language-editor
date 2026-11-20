use super::{
    TestDriverVisitor,
    render_shape::plain_path,
    scope::{self, CONTEXT, TREE},
};
use syn::ext::IdentExt;
#[path = "storybook_host_guard_test_ui_pattern.rs"]
mod ax_pattern;
#[path = "storybook_host_guard_test_ui_sink.rs"]
mod sink;

impl TestDriverVisitor {
    pub(super) fn is_run_ui(&self, call: &syn::ExprMethodCall) -> bool {
        self.run_ui_shape(call, None)
    }

    pub(super) fn run_ui_shape(&self, call: &syn::ExprMethodCall, frame: Option<&str>) -> bool {
        if call.method != "run_ui"
            || !call.attrs.is_empty()
            || call.args.len() != 2
            || call.turbofish.is_some()
            || !self.scope.has_type(&call.receiver, &self.origins, CONTEXT)
        {
            return false;
        }
        let Some(syn::Expr::Closure(closure)) = call.args.last() else {
            return false;
        };
        let Some(outer) = closure_parameter(closure) else {
            return false;
        };
        let Some(syn::Expr::MethodCall(panel)) = single_expression(&closure.body) else {
            return false;
        };
        self.is_panel(panel, &outer, frame)
    }

    fn is_panel(&self, call: &syn::ExprMethodCall, outer: &str, frame: Option<&str>) -> bool {
        if call.method != "show"
            || !call.attrs.is_empty()
            || call.args.len() != 2
            || call.turbofish.is_some()
            || !self.is_panel_default(&call.receiver)
            || call
                .args
                .first()
                .and_then(scope::expression_name)
                .as_deref()
                != Some(outer)
        {
            return false;
        }
        let Some(syn::Expr::Closure(closure)) = call.args.last() else {
            return false;
        };
        let Some(inner) = closure_parameter(closure) else {
            return false;
        };
        self.panel_body(&closure.body, &inner, frame)
    }

    pub(super) fn is_panel_default(&self, expr: &syn::Expr) -> bool {
        let syn::Expr::Call(call) = expr else {
            return false;
        };
        let syn::Expr::Path(path) = &*call.func else {
            return false;
        };
        call.args.is_empty()
            && call.attrs.is_empty()
            && plain_path(path)
            && path
                .path
                .segments
                .first()
                .is_some_and(|part| !self.scope.binds(&part.ident.unraw().to_string()))
            && self
                .origins
                .resolve(&path.path)
                .is_some_and(|parts| parts == ["egui", "CentralPanel", "default"])
    }

    pub(super) fn ax_closure_node(&self, call: &syn::ExprMethodCall) -> Option<String> {
        if !matches!(
            call.method.unraw().to_string().as_str(),
            "any" | "filter" | "filter_map" | "find_map"
        ) || call.args.len() != 1
        {
            return None;
        }
        if !self.is_node_iterator(&call.receiver) {
            return None;
        }
        let Some(syn::Expr::Closure(closure)) = call.args.first() else {
            return None;
        };
        ax_pattern::node_name(closure).filter(|name| self.scope.unique(name))
    }

    fn is_node_iterator(&self, receiver: &syn::Expr) -> bool {
        let syn::Expr::MethodCall(iter) = receiver else {
            return false;
        };
        let syn::Expr::Field(field) = &*iter.receiver else {
            return false;
        };
        iter.method == "iter"
            && iter.args.is_empty()
            && matches!(&field.member, syn::Member::Named(name) if name == "nodes")
            && self.scope.has_type(&field.base, &self.origins, TREE)
    }
}

pub(super) fn closure_parameter(closure: &syn::ExprClosure) -> Option<String> {
    if closure.inputs.len() != 1
        || closure.asyncness.is_some()
        || closure.capture.is_some()
        || !closure.attrs.is_empty()
        || !matches!(closure.output, syn::ReturnType::Default)
    {
        return None;
    }
    let syn::Pat::Ident(binding) = closure.inputs.first()? else {
        return None;
    };
    (binding.subpat.is_none() && binding.by_ref.is_none() && binding.attrs.is_empty())
        .then(|| binding.ident.unraw().to_string())
}

pub(super) fn single_expression(expr: &syn::Expr) -> Option<&syn::Expr> {
    match expr {
        syn::Expr::Block(block) if block.attrs.is_empty() && block.block.stmts.len() == 1 => {
            match block.block.stmts.first()? {
                syn::Stmt::Expr(expr, _) => Some(expr),
                _ => None,
            }
        }
        _ => Some(expr),
    }
}
