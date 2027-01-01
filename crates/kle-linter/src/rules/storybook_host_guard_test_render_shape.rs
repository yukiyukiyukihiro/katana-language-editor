use super::{TestDriverVisitor, scope::expression_name};

impl TestDriverVisitor {
    pub(super) fn is_driver_block(&self, block: &syn::Block) -> bool {
        let [
            syn::Stmt::Local(frame),
            syn::Stmt::Local(output),
            syn::Stmt::Expr(clear, _),
            syn::Stmt::Local(result),
            syn::Stmt::Expr(tail, None),
        ] = block.stmts.as_slice()
        else {
            return false;
        };
        let Some((frame_name, output_name)) = frame_names(frame, output) else {
            return false;
        };
        let Some(init) = &output.init else {
            return false;
        };
        matches!(&*init.expr, syn::Expr::MethodCall(call) if self.is_run_ui(call))
            && frame
                .init
                .as_ref()
                .is_some_and(|init| expression_name(&init.expr).as_deref() == Some("None"))
            && local_name(result).as_deref() == Some(frame_name.as_str())
            && is_clear(clear, &output_name)
            && result
                .init
                .as_ref()
                .is_some_and(|init| is_frame_result(&init.expr, &frame_name))
            && is_result_tuple(tail, &frame_name, &output_name)
    }
}

fn frame_names(frame: &syn::Local, output: &syn::Local) -> Option<(String, String)> {
    local_name(frame).zip(local_name(output))
}

pub(super) fn plain_path(path: &syn::ExprPath) -> bool {
    path.qself.is_none()
        && path.attrs.is_empty()
        && path
            .path
            .segments
            .iter()
            .all(|part| matches!(part.arguments, syn::PathArguments::None))
}

fn local_name(local: &syn::Local) -> Option<String> {
    match &local.pat {
        syn::Pat::Ident(binding) => Some(binding.ident.to_string()),
        syn::Pat::Type(typed) => match &*typed.pat {
            syn::Pat::Ident(binding) => Some(binding.ident.to_string()),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn is_clear(expr: &syn::Expr, output: &str) -> bool {
    let syn::Expr::MethodCall(call) = expr else {
        return false;
    };
    let syn::Expr::Field(field) = &*call.receiver else {
        return false;
    };
    call.method == "clear"
        && call.attrs.is_empty()
        && call.turbofish.is_none()
        && field.attrs.is_empty()
        && call.args.is_empty()
        && matches!(&field.member, syn::Member::Named(name) if name == "textures_delta")
        && expression_name(&field.base).as_deref() == Some(output)
}

fn is_frame_result(expr: &syn::Expr, frame: &str) -> bool {
    let syn::Expr::Try(outer) = expr else {
        return false;
    };
    let syn::Expr::MethodCall(map) = &*outer.expr else {
        return false;
    };
    let syn::Expr::Try(inner) = &*map.receiver else {
        return false;
    };
    let syn::Expr::MethodCall(ok) = &*inner.expr else {
        return false;
    };
    map.method == "map_err"
        && map.args.len() == 1
        && ok.method == "ok_or"
        && ok.args.len() == 1
        && expression_name(&ok.receiver).as_deref() == Some(frame)
}

pub(super) fn is_result_tuple(expr: &syn::Expr, frame: &str, output: &str) -> bool {
    let syn::Expr::Call(call) = expr else {
        return false;
    };
    let Some(syn::Expr::Tuple(tuple)) = call.args.first() else {
        return false;
    };
    expression_name(&call.func).as_deref() == Some("Ok")
        && call.args.len() == 1
        && tuple.elems.len() == 2
        && tuple.elems.first().and_then(expression_name).as_deref() == Some(frame)
        && tuple.elems.last().and_then(expression_name).as_deref() == Some(output)
}
