use super::{expr_path, record_statement, unit_ok};
use syn::{Expr, Stmt};

const GLOBAL_ACTION_STATEMENTS: usize = 3;

pub(super) fn valid_body(statements: &[Stmt], class: &str) -> bool {
    if class == "GlobalAction" {
        return statements.len() == GLOBAL_ACTION_STATEMENTS
            && retain_global_actions(&statements[0])
            && record_statement(&statements[1], class)
            && unit_ok(&statements[2]);
    }
    statements.len() == 2 && record_statement(&statements[0], class) && unit_ok(&statements[1])
}

fn retain_global_actions(statement: &Stmt) -> bool {
    let Stmt::Expr(Expr::MethodCall(extend), Some(_)) = statement else {
        return false;
    };
    let Expr::Field(field) = &*extend.receiver else {
        return false;
    };
    let arguments: Vec<_> = extend.args.iter().collect();
    let [argument] = arguments.as_slice() else {
        return false;
    };
    let Expr::MethodCall(cloned) = argument else {
        return false;
    };
    let Expr::MethodCall(iter) = &*cloned.receiver else {
        return false;
    };
    extend.method == "extend"
        && extend.turbofish.is_none()
        && expr_path(&field.base, "self")
        && matches!(&field.member, syn::Member::Named(name) if name == "global_action_events")
        && cloned.method == "cloned"
        && cloned.turbofish.is_none()
        && cloned.args.is_empty()
        && iter.method == "iter"
        && iter.turbofish.is_none()
        && iter.args.is_empty()
        && expr_path(&iter.receiver, "events")
}
