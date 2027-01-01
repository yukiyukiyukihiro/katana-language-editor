use super::{
    legacy,
    model::{CommandProgram, SourceProgram},
    source::{self, VerifiedPrograms},
};
use crate::source_closure::requirement_diagnostic::file_command_route::command_dispatch::match_action;
use syn::spanned::Spanned as _;

pub(super) mod routes;
mod rules;
pub(super) mod scope;
pub(super) mod workspace;

use scope::DispatchSite;

type CapturedCommands = (Vec<CommandProgram>, Vec<[DispatchSite; 2]>);

pub(super) fn derive(
    sources: &VerifiedPrograms<'_>,
    programs: &[SourceProgram],
) -> Result<CapturedCommands, String> {
    let inventory = legacy::registration::derive(&sources.legacy)?;
    let registrations = legacy::registration::file_commands(&inventory)?;
    if registrations.len() != rules::RULES.len() {
        return Err("file command population differs".into());
    }
    registrations
        .iter()
        .zip(rules::RULES)
        .map(|(entry, rule)| collect(sources, programs, entry, rule))
        .collect::<Result<Vec<_>, _>>()
        .map(|entries| entries.into_iter().unzip())
}

fn collect(
    sources: &VerifiedPrograms<'_>,
    programs: &[SourceProgram],
    entry: &legacy::model::OrderedRegistration,
    rule: &rules::Rule,
) -> Result<(CommandProgram, [DispatchSite; 2]), String> {
    if entry.id != rule.id {
        return Err("foreign command route order".into());
    }
    let sites = legacy::action_sites::ActionSites::derive(
        &sources.legacy,
        entry,
        rule.variant,
        rule.primary,
    )?;
    let branches = verify_arm(sources, &sites.dispatch, rule)?;
    require_programs(programs, rule.programs)?;
    Ok((
        CommandProgram {
            key: rule.key,
            registration: entry.clone(),
            definition: sites.definition,
            dispatch: sites.dispatch,
            pattern: sites.pattern,
            fallback: fallback(sources, rule.primary)?,
            program_ids: rule.programs.to_vec(),
        },
        branches,
    ))
}

fn verify_arm(
    sources: &VerifiedPrograms<'_>,
    site: &legacy::model::FixedAstSite,
    rule: &rules::Rule,
) -> Result<[DispatchSite; 2], String> {
    let ast = source::ast(sources, &site.path)?;
    let method = if rule.primary {
        "dispatch_action"
    } else {
        "dispatch_secondary"
    };
    let body = match_action(&ast.file, method)?
        .arms
        .iter()
        .find(|arm| {
            ast.site(arm.span(), "arm", "match_arm")
                .is_ok_and(|actual| actual.bytes == site.bytes)
        })
        .ok_or("missing exact dispatch arm")?;
    ast.check(body.span(), rule.arm, rule.id)?;
    scope::capture(&ast, site, body, method, rule.id)
}

fn fallback(
    sources: &VerifiedPrograms<'_>,
    primary: bool,
) -> Result<Option<legacy::model::FixedAstSite>, String> {
    if primary {
        return Ok(None);
    }
    let ast = source::ast(sources, legacy::pins::DISPATCH)?;
    let dispatch = match_action(&ast.file, "dispatch_action")?;
    let arm = dispatch.arms.last().ok_or("missing primary fallback")?;
    ast.check(
        arm.span(),
        "other => self.dispatch_secondary(ctx, other),",
        "primary fallback",
    )?;
    ast.site(arm.span(), "KatanaApp::dispatch_action", "primary_fallback")
        .map(Some)
}

fn require_programs(programs: &[SourceProgram], required: &[&str]) -> Result<(), String> {
    for id in required {
        if programs.iter().filter(|program| program.id == *id).count() != 1 {
            return Err(format!("missing or duplicate terminal program: {id}"));
        }
    }
    Ok(())
}
