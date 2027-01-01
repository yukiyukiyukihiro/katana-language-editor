use super::super::super::render_shape;
use super::{TestDriverVisitor, render::Render, stage::Stage, syntax as ast, types};

pub(super) const FINISH_STATEMENTS: usize = 6;

pub(super) fn validate(
    visitor: &TestDriverVisitor,
    stage: &Stage,
    render: &Render<'_>,
    statements: &[syn::Stmt; FINISH_STATEMENTS],
) -> Option<()> {
    let [dispatch, pending, bound, receipt, complete, tail] = statements;
    let dispatch_name = ast::binding(dispatch, true)?;
    let pending_name = ast::binding(pending, false)?;
    let bound_name = ast::binding(bound, false)?;
    let bind = ast::method(ast::fallible(ast::value(pending)?)?, "bind", 2)?;
    let forward = ast::method(ast::fallible(ast::value(bound)?)?, "forward", 1)?;
    if !types::dispatch(visitor, ast::value(dispatch)?)
        || !ast::named(&bind.receiver, &stage.session)
        || !ast::named(bind.args.first()?, &render.frame)
        || !ast::borrow(bind.args.last()?, &dispatch_name)
        || !ast::named(&forward.receiver, &stage.scope)
        || !ast::named(forward.args.first()?, &pending_name)
        || !receipt_assertion(visitor, receipt, &bound_name)
        || !ast::unique(visitor, &[&dispatch_name, &pending_name, &bound_name])
    {
        return None;
    }
    finish_result(visitor, complete, tail, &bound_name, &render.output)
}

fn receipt_assertion(visitor: &TestDriverVisitor, statement: &syn::Stmt, bound: &str) -> bool {
    let syn::Stmt::Macro(statement) = statement else {
        return false;
    };
    let mac = &statement.mac;
    if !statement.attrs.is_empty()
        || statement.semi_token.is_none()
        || !mac.path.is_ident("assert")
        || visitor.origins.reserved_macro("assert")
        || visitor.scope.binds("assert")
    {
        return false;
    }
    syn::parse2::<syn::Expr>(mac.tokens.clone())
        .ok()
        .is_some_and(|expr| {
            ast::receiver(&expr, &["receipt", "consumed_once"]).as_deref() == Some(bound)
        })
}

fn finish_result(
    visitor: &TestDriverVisitor,
    complete: &syn::Stmt,
    tail: &syn::Stmt,
    bound: &str,
    output: &str,
) -> Option<()> {
    let names = ast::tuple(complete)?;
    let [discarded, observed] = names.as_slice() else {
        return None;
    };
    let call = ast::method(ast::fallible(ast::value(complete)?)?, "complete", 0)?;
    if discarded != "_"
        || !ast::named(&call.receiver, bound)
        || !visitor.scope.unique(observed)
        || visitor.scope.binds("Ok")
        || visitor.origins.defines_name("Ok")
    {
        return None;
    }
    let tail = ast::expression(tail, false)?;
    (plain_result(tail) && render_shape::is_result_tuple(tail, observed, output)).then_some(())
}

fn plain_result(expr: &syn::Expr) -> bool {
    let syn::Expr::Call(call) = expr else {
        return false;
    };
    call.attrs.is_empty()
        && matches!(call.args.first(),
        Some(syn::Expr::Tuple(tuple)) if tuple.attrs.is_empty())
}
