use serde::Serialize;
use syn::{Block, File, Item};

use super::{ShortcutRule, SourceText, ordered_statements, rule, unique_method};
use crate::source_closure::requirement_diagnostic::file_command_route::SHORTCUTS;

const HANDLE: &str = "handle_shortcuts";
const CONSUME: &str = "command_shortcut_consumed";
const HANDLE_STATEMENTS: &[&str] = &[
    "let active_context = ShortcutContextResolver::resolve(&self.state, ctx);",
    "if active_context == ShortcutContext::Recording { return; }",
    "let os_bindings = self.state.config.settings.settings().shortcuts.current_os_bindings();",
    "let mut commands = CommandInventory::all();",
    "commands.sort_by(|a, b| {
        let count_mods = |cmd: &CommandInventoryItem| -> usize {
            let shortcuts: Vec<String> = if let Some(custom) = os_bindings.get(cmd.id) {
                vec![custom.clone()]
            } else {
                cmd.default_shortcuts.iter().map(|&s| s.to_string()).collect()
            };
            shortcuts.iter().map(|s| s.split('+').count()).max().unwrap_or(0)
        };
        count_mods(b).cmp(&count_mods(a))
    });",
    "for cmd in commands {
        if !ShortcutContextResolver::context_allows(cmd.context, active_context) { continue; }
        if !(cmd.is_available)(&self.state) { continue; }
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
    }",
];
const CONSUME_STATEMENTS: &[&str] = &[
    "let Some(parsed) = ShortcutKeyOps::parse_shortcut(raw_shortcut) else { return false; };",
    "if active_context == ShortcutContext::Editor && ShortcutKeyOps::editor_keeps_shortcut(&parsed) {
        return false;
    }",
    "ctx.input_mut(|i| i.consume_shortcut(&parsed))",
];

#[derive(Serialize)]
pub(in crate::source_closure) struct ShortcutDispatch {
    pub(in crate::source_closure) registered_action_selection: ShortcutRule,
    pub(in crate::source_closure) input_consumption: ShortcutRule,
}

pub(super) fn capture(text: &str) -> Result<ShortcutDispatch, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let handler = unique_method(&syntax, "KatanaApp", HANDLE)?;
    Ok(ShortcutDispatch {
        registered_action_selection: rule(
            SHORTCUTS,
            text,
            HANDLE,
            ordered_statements(&source, &handler.block)?,
            HANDLE_STATEMENTS,
            &["shortcut.priority", "shortcut.command-inventory-family"],
        )?,
        input_consumption: rule(
            SHORTCUTS,
            text,
            CONSUME,
            ordered_statements(&source, consume_block(&syntax)?)?,
            CONSUME_STATEMENTS,
            &[
                "shortcut.text-entry-reservation",
                "shortcut.image-paste-exception",
            ],
        )?,
    })
}

fn consume_block(syntax: &File) -> Result<&Block, String> {
    let blocks = syntax
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) if function.sig.ident == CONSUME => Some(function.block.as_ref()),
            _ => None,
        })
        .collect::<Vec<_>>();
    match blocks.as_slice() {
        [block] => Ok(block),
        _ => Err(format!("expected one top-level {CONSUME} in {SHORTCUTS}")),
    }
}

#[cfg(test)]
#[path = "shortcut_dispatch_tests.rs"]
mod tests;
