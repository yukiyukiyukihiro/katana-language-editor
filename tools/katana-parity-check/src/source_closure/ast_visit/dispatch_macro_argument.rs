use syn::{Expr, spanned::Spanned};

use super::syntax::path_to_syntax;

pub(super) struct DirectSelfCallMacroArgument {
    pub(super) outer_call: String,
    pub(super) macro_name: String,
    pub(super) argument_index: usize,
    pub(super) argument_span: String,
}

pub(super) fn direct_self_call_macro_arguments(
    expression: &Expr,
    file: &str,
) -> Vec<DirectSelfCallMacroArgument> {
    match expression {
        Expr::MethodCall(call) if matches!(call.receiver.as_ref(), Expr::Path(path) if path.path.is_ident("self")) =>
        {
            let outer_call = format!("self.{}", call.method);
            call.args
                .iter()
                .enumerate()
                .filter_map(|(argument_index, argument)| match argument {
                    Expr::Macro(macro_expr) => Some(DirectSelfCallMacroArgument {
                        outer_call: outer_call.clone(),
                        macro_name: path_to_syntax(&macro_expr.mac.path),
                        argument_index,
                        argument_span: super::super::ast_resolution::span_to_text(
                            file,
                            &macro_expr.span(),
                        ),
                    }),
                    _ => None,
                })
                .collect()
        }
        Expr::Block(block) if block.block.stmts.len() == 1 => match block.block.stmts.first() {
            Some(syn::Stmt::Expr(tail, None)) => direct_self_call_macro_arguments(tail, file),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}
