use syn::{Expr, Pat};

use super::EdgeVisitor;

pub(super) fn is_multiline_builder_chain(expr: &Expr, require_egui: bool) -> bool {
    match expr {
        Expr::Call(call) => {
            let Expr::Path(path) = call.func.as_ref() else {
                return false;
            };
            let symbol = EdgeVisitor::path_symbol(&path.path);
            if require_egui {
                symbol == "egui::TextEdit::multiline"
            } else {
                symbol.ends_with("TextEdit::multiline")
            }
        }
        Expr::MethodCall(call) => is_multiline_builder_chain(call.receiver.as_ref(), require_egui),
        Expr::Group(group) => is_multiline_builder_chain(group.expr.as_ref(), require_egui),
        Expr::Paren(paren) => is_multiline_builder_chain(paren.expr.as_ref(), require_egui),
        _ => false,
    }
}

pub(super) fn plain_binding_name(pat: &Pat) -> Option<String> {
    let Pat::Ident(binding) = pat else {
        return None;
    };
    binding.subpat.is_none().then(|| binding.ident.to_string())
}
