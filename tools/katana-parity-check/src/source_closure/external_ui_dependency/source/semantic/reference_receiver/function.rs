use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::{Expr, ImplItemFn, Item, Stmt};

use super::{BoundNames, Calls, ExternalUiDirectSemanticEdge, Hazards, reference_parameters};

pub(super) fn collect_function(
    path: &str,
    function: &ImplItemFn,
    edges: &mut Vec<ExternalUiDirectSemanticEdge>,
) {
    let mut bindings = reference_parameters(&function.sig);
    for statement in &function.block.stmts {
        if !collect_statement(path, statement, &mut bindings, edges) {
            break;
        }
    }
}

fn collect_statement(
    path: &str,
    statement: &Stmt,
    bindings: &mut BTreeSet<String>,
    edges: &mut Vec<ExternalUiDirectSemanticEdge>,
) -> bool {
    let mut hazards = Hazards::default();
    hazards.visit_stmt(statement);
    if hazards.has_macro || is_unsupported_item(statement, bindings) {
        return false;
    }
    if let Some(expression) = statement_expression(statement) {
        Calls {
            path,
            bindings,
            edges,
        }
        .visit_expr(expression);
    }
    remove_shadowed_bindings(statement, bindings);
    true
}

fn is_unsupported_item(statement: &Stmt, bindings: &BTreeSet<String>) -> bool {
    match statement {
        Stmt::Item(Item::Const(item)) => bindings.contains(&item.ident.to_string()),
        Stmt::Item(_) => true,
        _ => false,
    }
}

fn statement_expression(statement: &Stmt) -> Option<&Expr> {
    match statement {
        Stmt::Local(local) => local.init.as_ref().map(|init| init.expr.as_ref()),
        Stmt::Expr(expression, _) => Some(expression),
        _ => None,
    }
}

fn remove_shadowed_bindings(statement: &Stmt, bindings: &mut BTreeSet<String>) {
    if let Stmt::Local(local) = statement {
        let mut names = BoundNames::default();
        names.visit_pat(&local.pat);
        for name in names.0 {
            bindings.remove(&name);
        }
    }
}
