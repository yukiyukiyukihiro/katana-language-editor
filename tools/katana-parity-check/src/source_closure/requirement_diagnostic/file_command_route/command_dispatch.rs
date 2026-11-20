use std::collections::BTreeMap;

use serde::Serialize;
use syn::{Arm, Expr, ExprMatch, File, Stmt, spanned::Spanned};

use super::{
    inventory::{CommandInventoryEvidence, syntax::unique_method},
    shortcut_arbitration::tokens,
};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};

#[path = "command_dispatch_pattern.rs"]
mod pattern;

const PRIMARY: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const SECONDARY: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const TERTIARY: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const STAGES: [StageSpec; 3] = [
    StageSpec {
        path: PRIMARY,
        method: "dispatch_action",
        fallback: "other => self.dispatch_secondary(ctx, other),",
    },
    StageSpec {
        path: SECONDARY,
        method: "dispatch_secondary",
        fallback: "_ => self.dispatch_tertiary(ctx, action),",
    },
    StageSpec {
        path: TERTIARY,
        method: "dispatch_tertiary",
        fallback: "_ => {}",
    },
];

struct StageSpec {
    path: &'static str,
    method: &'static str,
    fallback: &'static str,
}

struct Stage {
    path: &'static str,
    file_sha256: String,
    variants: BTreeMap<String, SyntaxEvidence>,
    fallback: SyntaxEvidence,
}

#[derive(Serialize)]
pub(super) struct CommandDispatch {
    command_id: String,
    action_variant: String,
    steps: Vec<DispatchStep>,
}

#[derive(Serialize)]
struct DispatchStep {
    path: &'static str,
    file_sha256: String,
    forwarded: bool,
    arm: SyntaxEvidence,
}

pub(super) fn capture(
    inventory: &CommandInventoryEvidence,
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Result<Vec<CommandDispatch>, String> {
    let stages = STAGES
        .iter()
        .map(|spec| stage(spec, &read(spec.path)?))
        .collect::<Result<Vec<_>, _>>()?;
    inventory
        .actions()
        .map(|action| {
            let (id, action) = action?;
            route(&stages, id, action)
        })
        .collect()
}

fn route(stages: &[Stage], id: &str, action: &str) -> Result<CommandDispatch, String> {
    let action_variant = pattern::registered_variant(action)?;
    let mut steps = Vec::new();
    for stage in stages {
        let target = stage.variants.get(&action_variant);
        steps.push(DispatchStep {
            path: stage.path,
            file_sha256: stage.file_sha256.clone(),
            forwarded: target.is_none(),
            arm: target.unwrap_or(&stage.fallback).clone(),
        });
        if target.is_some() {
            return Ok(CommandDispatch {
                command_id: id.to_string(),
                action_variant,
                steps,
            });
        }
    }
    Err(format!(
        "no dispatch arm for command {id} ({action_variant})"
    ))
}

fn stage(spec: &StageSpec, text: &str) -> Result<Stage, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let dispatch = match_action(&syntax, spec.method)?;
    let source = SourceText::new(text, &syntax)?;
    let (fallback, arms) = dispatch
        .arms
        .split_last()
        .ok_or("missing dispatch fallback")?;
    let fallback = source.evidence(fallback.span())?;
    if tokens(&fallback.raw)? != tokens(spec.fallback)? {
        return Err(format!("dispatch fallback changed in {}", spec.path));
    }
    Ok(Stage {
        path: spec.path,
        file_sha256: sha256_hex(text.as_bytes()),
        variants: variants(arms, &source)?,
        fallback,
    })
}

fn variants(
    arms: &[Arm],
    source: &SourceText<'_>,
) -> Result<BTreeMap<String, SyntaxEvidence>, String> {
    let mut variants = BTreeMap::new();
    for arm in arms {
        if !arm.attrs.is_empty() {
            return Err("conditional dispatch arm needs separate source review".into());
        }
        let evidence = source.evidence(arm.span())?;
        for name in pattern::arm_variants(&arm.pat)? {
            if variants.insert(name.clone(), evidence.clone()).is_some() {
                return Err(format!("duplicate dispatch variant {name}"));
            }
        }
    }
    Ok(variants)
}

pub(in crate::source_closure) fn match_action<'a>(
    syntax: &'a File,
    name: &str,
) -> Result<&'a ExprMatch, String> {
    let method = unique_method(syntax, "KatanaApp", name)?;
    let [Stmt::Expr(Expr::Match(dispatch), None)] = method.block.stmts.as_slice() else {
        return Err("dispatcher is not one top-level match".into());
    };
    if !matches!(dispatch.expr.as_ref(), Expr::Path(path) if path.path.is_ident("action")) {
        return Err("dispatcher does not match the supplied action".into());
    }
    Ok(dispatch)
}

#[cfg(test)]
#[path = "command_dispatch_tests.rs"]
mod tests;
