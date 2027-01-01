use syn::spanned::Spanned;

use super::{DRAG, RouteSpan, matches_tokens, method, span};

const MOVEMENT_CONDITION: &str = "src != to_physical && src + 1 != to_physical";
const MOVEMENT_BODY: &str =
    "{ return Some(AppAction::ReorderDocument { from: src, to: to_physical, new_group_id, }); }";
const GROUP_ACTION: &str =
    "{ Some(AppAction::ReorderDocument { from: src, to: src, new_group_id, }) }";
const IN_GROUP_LOOKUP: &str = "let in_group = self.tab_groups.iter().find(|g| g.id == *g_id).is_some_and(|g| g.members.contains(&path_str));";
const IN_ANY_LOOKUP: &str =
    "let in_any = self.tab_groups.iter().any(|g| g.members.contains(&path_str));";

pub(super) fn verify(source: &str) -> Result<Vec<RouteSpan>, String> {
    let file = syn::parse_file(source).map_err(|error| error.to_string())?;
    let resolve = method(&file, "build_action")?;
    let maybe_group_change = method(&file, "maybe_group_change_action")?;
    let same_position = verify_same_position_route(resolve)?;
    let (already_member, already_ungrouped, unresolved) =
        verify_membership_match(maybe_group_change)?;
    Ok(vec![
        span(
            DRAG,
            "same_physical_position_maybe_group_change_action",
            same_position,
        ),
        span(DRAG, "already_member_no_action", already_member),
        span(DRAG, "already_ungrouped_no_action", already_ungrouped),
        span(DRAG, "unresolved_membership_no_action", unresolved),
    ])
}

fn verify_same_position_route(method: &syn::ImplItemFn) -> Result<proc_macro2::Span, String> {
    let statements = &method.block.stmts;
    if statements.len() < 2 {
        return Err("expected same-position route tail after movement branch".into());
    }
    let movement = &statements[statements.len() - 2];
    let tail = &statements[statements.len() - 1];
    let syn::Stmt::Expr(syn::Expr::If(branch), _) = movement else {
        return Err("same-position route is not preceded by movement branch".into());
    };
    if branch.else_branch.is_some()
        || !matches_tokens(branch.cond.span(), MOVEMENT_CONDITION)?
        || !matches_tokens(branch.then_branch.span(), MOVEMENT_BODY)?
    {
        return Err("movement branch condition or body changed".into());
    }
    let syn::Stmt::Expr(expression, semi) = tail else {
        return Err("same-position route tail is not a direct expression".into());
    };
    if semi.is_some() || !is_direct_group_change_call(expression)? {
        return Err("same-position route tail changed".into());
    }
    Ok(expression.span())
}

fn is_direct_group_change_call(expression: &syn::Expr) -> Result<bool, String> {
    let syn::Expr::MethodCall(call) = expression else {
        return Ok(false);
    };
    let Some(argument) = call.args.first() else {
        return Ok(false);
    };
    Ok(call.method == "maybe_group_change_action"
        && call.args.len() == 1
        && matches_tokens(call.receiver.span(), "self")?
        && matches_tokens(argument.span(), "new_group_id")?)
}

fn verify_membership_match(
    method: &syn::ImplItemFn,
) -> Result<(proc_macro2::Span, proc_macro2::Span, proc_macro2::Span), String> {
    let Some(syn::Stmt::Expr(syn::Expr::Match(expression), None)) = method.block.stmts.last()
    else {
        return Err("expected a direct membership match as the return expression".into());
    };
    if !matches_tokens(expression.expr.span(), "&new_group_id")? {
        return Err("membership match selector changed".into());
    }
    let [member, ungrouped, unresolved] = expression.arms.as_slice() else {
        return Err("membership match arms are not complete".into());
    };
    verify_arm(member, "Some(Some(g_id))")?;
    verify_arm(ungrouped, "Some(None)")?;
    verify_arm(unresolved, "None")?;
    if !matches_tokens(unresolved.body.span(), "None")? {
        return Err("unresolved membership arm body changed".into());
    }
    Ok((
        verify_no_action_arm(member, "!in_group", IN_GROUP_LOOKUP)?,
        verify_no_action_arm(ungrouped, "in_any", IN_ANY_LOOKUP)?,
        unresolved.span(),
    ))
}

fn verify_arm(arm: &syn::Arm, pattern: &str) -> Result<(), String> {
    if !arm.attrs.is_empty()
        || matches!(&arm.pat, syn::Pat::Guard(_))
        || !matches_tokens(arm.pat.span(), pattern)?
    {
        return Err(format!(
            "expected an unconditional membership arm: {pattern}"
        ));
    }
    Ok(())
}

fn verify_no_action_arm(
    arm: &syn::Arm,
    condition: &str,
    lookup: &str,
) -> Result<proc_macro2::Span, String> {
    let syn::Expr::Block(block) = arm.body.as_ref() else {
        return Err("membership action arm must be a block".into());
    };
    let [
        syn::Stmt::Local(local),
        syn::Stmt::Expr(syn::Expr::If(branch), None),
    ] = block.block.stmts.as_slice()
    else {
        return Err("membership action arm must contain one lookup and one if".into());
    };
    if !matches_tokens(local.span(), lookup)? {
        return Err("membership lookup changed".into());
    }
    if !matches_tokens(branch.cond.span(), condition)?
        || !matches_tokens(branch.then_branch.span(), GROUP_ACTION)?
    {
        return Err("membership action condition or body changed".into());
    }
    let Some((_, else_expression)) = branch.else_branch.as_ref() else {
        return Err("membership action must have an else branch".into());
    };
    if !matches_tokens(else_expression.span(), "{ None }")? {
        return Err("membership no-action else body changed".into());
    }
    Ok(else_expression.span())
}
