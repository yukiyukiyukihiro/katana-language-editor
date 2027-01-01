use super::super::{
    continuations::result::workspace_arms,
    legacy::ast::only,
    links::{placement::dialog_child, program},
    model::{CallLink, FamilyCdSource, NodeKind, SourceProgram},
    source::{self, VerifiedPrograms},
    specs,
};
use super::scope::{self, DispatchSite};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::unique_method;
use syn::{Expr, Stmt, spanned::Spanned as _};

const RESULT: &str = "workspace_result";

pub(in super::super) fn capture(
    sources: &VerifiedPrograms<'_>,
    programs: &[SourceProgram],
    calls: &[CallLink],
) -> Result<Vec<[DispatchSite; 2]>, String> {
    let spec = specs::find(RESULT)?;
    let ast = source::ast(sources, spec.path)?;
    let method = unique_method(&ast.file, spec.owner, spec.method)?;
    let [Stmt::Expr(Expr::Match(dialog), None)] = method.block.stmts.as_slice() else {
        return Err("workspace dialog is not a single match".into());
    };
    let roles = workspace_arms(program(programs, RESULT)?, calls)?;
    if dialog.arms.len() != roles.len() {
        return Err("workspace dialog arm population differs".into());
    }
    /* WHY: 同じ空ブロックを取り違えないよう、検証した各役割を原本のarm全体に結ぶ。 */
    let mut pairs = Vec::new();
    for arm in &dialog.arms {
        let site = ast.site(arm.span(), spec.method, "match_arm")?;
        let (_, outcome) = only(
            roles
                .iter()
                .copied()
                .filter(|(node, _)| node.site.bytes == site.bytes)
                .collect(),
            "workspace dialog outcome",
        )?;
        pairs.push(scope::capture(&ast, &site, arm, spec.method, outcome)?);
    }
    Ok(pairs)
}

pub(super) fn require(
    evidence: &FamilyCdSource,
    pairs: &[[DispatchSite; 2]],
) -> Result<(), String> {
    let result = program(&evidence.programs, RESULT)?;
    let roles = workspace_arms(result, &evidence.links)?;
    if pairs.len() != roles.len() {
        return Err("workspace dialog result population differs".into());
    }
    for (arm, outcome) in roles {
        let pattern = dialog_child(result, arm, NodeKind::Pattern)?;
        let body = dialog_child(result, arm, NodeKind::Expression)?;
        only(
            pairs
                .iter()
                .filter(|[pat, expr]| {
                    pat.matches_node(outcome, "match", &pattern.site)
                        && expr.matches_node(outcome, "match_body", &body.site)
                })
                .collect(),
            "workspace dialog pattern and effect",
        )?;
    }
    Ok(())
}
