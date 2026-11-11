use std::path::Path;

use serde::Serialize;
use syn::{Expr, Pat, Stmt, spanned::Spanned};

use super::{
    UPDATE,
    inventory::syntax::{unique_impl_method, unique_method},
    shortcut_arbitration::{ShortcutRule, fixed_text, ordered_statements, rule, tokens},
};
use crate::source_closure::requirement_reference_catalog::source_text::SourceText;

#[path = "save_dispatch_statements.rs"]
mod statements;

const ACTION: &str = "crates/katana-ui/src/app/action/mod.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const DOCUMENT: &str = "crates/katana-ui/src/app/document.rs";
const OWNER: &str = "KatanaApp";
const REQUIREMENTS: &[&str] = &["shortcut.command-inventory-family"];
const SAVE_PATTERN: &str = "AppAction::SaveDocument";
const SAVE_ARM: &[&str] = &["AppAction::SaveDocument => self.handle_save_document(),"];

#[derive(Serialize)]
pub(super) struct SaveDispatch {
    frame: ShortcutRule,
    take_action: ShortcutRule,
    process_action: ShortcutRule,
    save_arm: ShortcutRule,
    save_handler: ShortcutRule,
}

pub(super) fn capture(root: &Path, update: &str) -> Result<SaveDispatch, String> {
    let action = fixed_text(root, ACTION)?;
    let dispatch = fixed_text(root, DISPATCH)?;
    let document = fixed_text(root, DOCUMENT)?;
    capture_text(update, &action, &dispatch, &document)
}

fn capture_text(
    update: &str,
    action: &str,
    dispatch: &str,
    document: &str,
) -> Result<SaveDispatch, String> {
    let (take_action, process_action) = action_methods(action)?;
    Ok(SaveDispatch {
        frame: frame(update)?,
        take_action,
        process_action,
        save_arm: save_arm(dispatch)?,
        save_handler: save_handler(document)?,
    })
}

fn frame(text: &str) -> Result<ShortcutRule, String> {
    let name = "poll_and_prepare";
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let method = unique_method(&syntax, OWNER, name)?;
    let source = SourceText::new(text, &syntax)?;
    let all = ordered_statements(&source, &method.block)?;
    let first_expected = tokens(statements::FRAME_START)?;
    let mut start = None;
    for (index, statement) in all.iter().enumerate() {
        if tokens(&statement.raw)? == first_expected && start.replace(index).is_some() {
            return Err("frame queues shortcuts more than once".into());
        }
    }
    let start = start.ok_or("frame has no top-level shortcut call")?;
    rule(
        UPDATE,
        text,
        name,
        all.into_iter().skip(start).collect(),
        statements::FRAME,
        REQUIREMENTS,
    )
}

fn action_methods(text: &str) -> Result<(ShortcutRule, ShortcutRule), String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let take = unique_impl_method(&syntax, OWNER, Some("ActionOps"), "take_action")?;
    let process = unique_impl_method(&syntax, OWNER, Some("ActionOps"), "process_action")?;
    let first = process
        .block
        .stmts
        .first()
        .ok_or("empty action processor")?;
    Ok((
        rule(
            ACTION,
            text,
            "take_action",
            ordered_statements(&source, &take.block)?,
            statements::TAKE,
            REQUIREMENTS,
        )?,
        rule(
            ACTION,
            text,
            "process_action",
            vec![source.evidence(first.span())?],
            statements::PROCESS,
            REQUIREMENTS,
        )?,
    ))
}

fn save_arm(text: &str) -> Result<ShortcutRule, String> {
    let name = "dispatch_action";
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let method = unique_method(&syntax, OWNER, name)?;
    let [Stmt::Expr(Expr::Match(dispatch), None)] = method.block.stmts.as_slice() else {
        return Err("dispatcher is not one top-level match".into());
    };
    if !matches!(dispatch.expr.as_ref(), Expr::Path(path) if path.path.is_ident("action")) {
        return Err("dispatcher does not match the supplied action".into());
    }
    let source = SourceText::new(text, &syntax)?;
    let pattern = tokens(SAVE_PATTERN)?;
    let mut arms = Vec::new();
    for arm in &dispatch.arms {
        let pattern_evidence = source.evidence(arm.pat.span())?;
        if tokens(&pattern_evidence.raw)? == pattern {
            arms.push(source.evidence(arm.span())?);
        } else if arms.is_empty() && !distinct_action_variant(&arm.pat) {
            return Err("non-variant match arm precedes the save action".into());
        }
    }
    rule(DISPATCH, text, name, arms, SAVE_ARM, REQUIREMENTS)
}

fn distinct_action_variant(pattern: &Pat) -> bool {
    let path = match pattern {
        Pat::Path(value) => &value.path,
        Pat::Struct(value) => &value.path,
        Pat::TupleStruct(value) => &value.path,
        _ => return false,
    };
    path.segments.len() == 2
        && path
            .segments
            .first()
            .is_some_and(|part| part.ident == "AppAction")
        && path
            .segments
            .last()
            .is_some_and(|part| part.ident != "SaveDocument")
}

fn save_handler(text: &str) -> Result<ShortcutRule, String> {
    let name = "handle_save_document";
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let method = unique_impl_method(&syntax, OWNER, Some("DocumentOps"), name)?;
    let source = SourceText::new(text, &syntax)?;
    rule(
        DOCUMENT,
        text,
        name,
        ordered_statements(&source, &method.block)?,
        statements::SAVE,
        REQUIREMENTS,
    )
}

#[cfg(test)]
#[path = "save_dispatch_tests.rs"]
mod tests;
