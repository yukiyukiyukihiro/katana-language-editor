use super::super::{
    render_shape::plain_path,
    scope::{self, ROOT},
};
use super::{TestDriverVisitor, single_expression};

impl TestDriverVisitor {
    pub(super) fn panel_body(&self, body: &syn::Expr, inner: &str, frame: Option<&str>) -> bool {
        match (single_expression(body), frame) {
            (Some(syn::Expr::Assign(assignment)), None) => {
                self.is_frame_assignment(assignment, inner)
            }
            (Some(syn::Expr::MethodCall(record)), Some(frame)) => {
                self.is_frame_record(record, inner, frame)
            }
            _ => false,
        }
    }

    fn is_frame_record(&self, record: &syn::ExprMethodCall, ui: &str, frame: &str) -> bool {
        record.method == "record"
            && record.attrs.is_empty()
            && record.turbofish.is_none()
            && scope::expression_name(&record.receiver).as_deref() == Some(frame)
            && record.args.len() == 1
            && matches!(record.args.first(), Some(syn::Expr::MethodCall(root)) if self.is_root_show(root, ui))
    }

    fn is_frame_assignment(&self, assignment: &syn::ExprAssign, ui: &str) -> bool {
        if !assignment.attrs.is_empty()
            || !scope::expression_name(&assignment.left).is_some_and(|name| name != ui)
        {
            return false;
        }
        let syn::Expr::Call(some) = &*assignment.right else {
            return false;
        };
        if !self.is_some_call(some) {
            return false;
        }
        let Some(syn::Expr::MethodCall(root)) = some.args.first() else {
            return false;
        };
        self.is_root_show(root, ui)
    }

    fn is_root_show(&self, root: &syn::ExprMethodCall, ui: &str) -> bool {
        root.method == "show"
            && root.attrs.is_empty()
            && root.turbofish.is_none()
            && root.args.len() == 1
            && root
                .args
                .first()
                .and_then(scope::expression_name)
                .as_deref()
                == Some(ui)
            && self.scope.has_type(&root.receiver, &self.origins, ROOT)
    }

    fn is_some_call(&self, call: &syn::ExprCall) -> bool {
        let syn::Expr::Path(path) = &*call.func else {
            return false;
        };
        call.attrs.is_empty()
            && plain_path(path)
            && path.path.is_ident("Some")
            && !self.origins.reserved_macro("Some")
            && !self.scope.binds("Some")
            && call.args.len() == 1
    }
}
