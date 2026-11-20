use syn::{Expr, Stmt, spanned::Spanned as _};

use super::super::{ast::Ast, model::FixedAstSite};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::unique_method;

pub(super) fn collect(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    let owner = "KatanaApp::handle_shortcuts";
    let command_loop = command_loop(ast)?;
    ast.check(command_loop.span(), WINNER_LOOP, "winner loop")?;
    let mut sites = loop_statement_sites(ast, command_loop, owner)?;
    sites.extend(consume_sites(ast, command_loop, owner)?);
    Ok(sites)
}

fn command_loop<'a>(ast: &'a Ast<'_>) -> Result<&'a syn::ExprForLoop, String> {
    let handler = unique_method(&ast.file, "KatanaApp", "handle_shortcuts")?;
    let Some(Stmt::Expr(Expr::ForLoop(command_loop), _)) = handler.block.stmts.last() else {
        return Err("missing verified shortcut loop".into());
    };
    Ok(command_loop)
}

fn loop_statement_sites(
    ast: &Ast<'_>,
    command_loop: &syn::ExprForLoop,
    owner: &'static str,
) -> Result<Vec<FixedAstSite>, String> {
    command_loop
        .body
        .stmts
        .iter()
        .map(|stmt| ast.site(stmt.span(), owner, "loop_statement"))
        .collect()
}

fn consume_sites(
    ast: &Ast<'_>,
    command_loop: &syn::ExprForLoop,
    owner: &'static str,
) -> Result<Vec<FixedAstSite>, String> {
    let Some(Stmt::Expr(Expr::If(consume), _)) = command_loop.body.stmts.last() else {
        return Err("missing verified consume guard".into());
    };
    let mut sites = vec![ast.site(consume.cond.span(), owner, "consume_guard")?];
    sites.extend(
        consume
            .then_branch
            .stmts
            .iter()
            .map(|stmt| ast.site(stmt.span(), owner, "consume_success_statement"))
            .collect::<Result<Vec<_>, _>>()?,
    );
    Ok(sites)
}

const WINNER_LOOP: &str = r#"for cmd in commands {
    if !ShortcutContextResolver::context_allows(cmd.context, active_context) {
        continue;
    }
    if !(cmd.is_available)(&self.state) {
        continue;
    }
    let shortcuts_to_try: Vec<String> = if let Some(custom) = os_bindings.get(cmd.id) {
        vec![custom.clone()]
    } else {
        cmd.default_shortcuts.iter().map(|&s| s.to_string()).collect()
    };
    if shortcuts_to_try.iter().any(|raw_shortcut|
        command_shortcut_consumed(ctx, active_context, raw_shortcut))
    {
        self.pending_action = cmd.action.clone();
        break;
    }
}"#;
