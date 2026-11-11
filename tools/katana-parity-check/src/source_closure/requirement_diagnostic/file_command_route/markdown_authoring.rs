use std::{collections::BTreeMap, path::Path};

use serde::Serialize;
use syn::{Expr, Stmt, spanned::Spanned};

use super::{
    inventory::{CommandInventoryEvidence, syntax::unique_method},
    shortcut_arbitration::{ShortcutRule, fixed_text, ordered_statements, rule},
};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};

#[path = "markdown_authoring_effects.rs"]
mod effects;
#[path = "markdown_authoring_source.rs"]
mod expected;
#[path = "markdown_authoring_patterns.rs"]
mod patterns;

const APPLY: &str = "crates/katana-ui/src/views/panels/editor/authoring.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_authoring.rs";
const SHORTCUT: &str = "shortcut.command-inventory-family";
const OPERATION_COUNT: usize = 14;

#[derive(Serialize)]
pub(super) struct MarkdownAuthoring {
    handler: ShortcutRule,
    apply_prelude: ShortcutRule,
    apply_path: &'static str,
    apply_file_sha256: String,
    operations: Vec<Operation>,
    edit_effects: Vec<ShortcutRule>,
}

#[derive(Serialize)]
struct Operation {
    command_id: String,
    constructor: String,
    operation: String,
    transformation: SyntaxEvidence,
}

pub(super) fn capture(
    root: &Path,
    inventory: &CommandInventoryEvidence,
) -> Result<MarkdownAuthoring, String> {
    let apply = fixed_text(root, APPLY)?;
    let operations = apply_operations(&apply)?;
    Ok(MarkdownAuthoring {
        handler: handler(&fixed_text(root, HANDLER)?)?,
        apply_prelude: operations.prelude,
        apply_path: APPLY,
        apply_file_sha256: sha256_hex(apply.as_bytes()),
        operations: connect_inventory(inventory, operations.arms)?,
        edit_effects: effects::capture(root)?,
    })
}

fn connect_inventory(
    inventory: &CommandInventoryEvidence,
    mut arms: BTreeMap<String, SyntaxEvidence>,
) -> Result<Vec<Operation>, String> {
    let mut operations = Vec::new();
    for entry in inventory.actions() {
        let (command_id, constructor) = entry?;
        let Some(operation) = patterns::operation_variant(constructor)? else {
            continue;
        };
        let transformation = arms.remove(&operation).ok_or_else(|| {
            format!("missing or duplicate Markdown operation for {command_id}: {operation}")
        })?;
        operations.push(Operation {
            command_id: command_id.to_string(),
            constructor: constructor.to_string(),
            operation,
            transformation,
        });
    }
    if !arms.is_empty() || operations.len() != OPERATION_COUNT {
        return Err("fixed Markdown registration and transformation inventories differ".into());
    }
    Ok(operations)
}

struct ApplyOperations {
    prelude: ShortcutRule,
    arms: BTreeMap<String, SyntaxEvidence>,
}

fn apply_operations(text: &str) -> Result<ApplyOperations, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_method(&syntax, "MarkdownAuthoringOps", "apply")?;
    let [prelude @ .., Stmt::Expr(Expr::Match(dispatch), None)] = method.block.stmts.as_slice()
    else {
        return Err("expected final Markdown operation match".into());
    };
    if !matches!(dispatch.expr.as_ref(), Expr::Path(path) if path.path.is_ident("op")) {
        return Err("Markdown apply does not match the supplied operation".into());
    }
    let statements = prelude
        .iter()
        .map(|stmt| source.evidence(stmt.span()))
        .collect::<Result<_, _>>()?;
    let prelude = rule(
        APPLY,
        text,
        "apply",
        statements,
        expected::PRELUDE,
        &[SHORTCUT],
    )?;
    Ok(ApplyOperations {
        prelude,
        arms: patterns::operation_arms(&dispatch.arms, &source)?,
    })
}

fn handler(text: &str) -> Result<ShortcutRule, String> {
    let name = "handle_action_author_markdown";
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_method(&syntax, "KatanaApp", name)?;
    let statements = ordered_statements(&source, &method.block)?;
    rule(
        HANDLER,
        text,
        name,
        statements,
        expected::HANDLER,
        &[SHORTCUT, "text.cursor-restore", "context.reference-reject"],
    )
}

#[cfg(test)]
#[path = "markdown_authoring_tests.rs"]
mod tests;
