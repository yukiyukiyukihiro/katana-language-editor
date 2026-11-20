pub(super) const REGISTRATION_MUTATIONS: &[(&str, &str)] = &[
    ("AppAction::SaveDocument", "OtherAction::SaveDocument"),
    (
        "state.document.active_doc_idx.is_some()",
        "state.document.active_doc_idx.is_none()",
    ),
    (
        "state.document.active_doc_idx.is_some()",
        "state.workspace.data.is_some()",
    ),
    (
        "action: AppAction::SaveDocument,\n                group: CommandGroup::File,\n                context: ShortcutContext::Global",
        "action: AppAction::SaveDocument,\n                group: CommandGroup::File,\n                context: ShortcutContext::Editor",
    ),
    (r#"&["primary+S"]"#, r#"&["primary+Shift+S"]"#),
    ("file.save", "file.close_document"),
    ("action: AppAction::SaveDocument,", ""),
];
pub(super) const SELECTION_MUTATIONS: &[(&str, &str)] = &[
    (
        "if active_context == ShortcutContext::Recording",
        "if false",
    ),
    (
        "os_bindings.get(cmd.id)",
        "os_bindings.get(\"another.command\")",
    ),
    ("commands.sort_by", "commands.sort_unstable_by"),
    ("                break;", "                continue;"),
    (
        "self.pending_action = cmd.action.clone();",
        "self.pending_action = AppAction::SaveDocument;",
    ),
    ("i.consume_shortcut(&parsed)", "true"),
    ("ShortcutKeyOps::editor_keeps_shortcut(&parsed)", "false"),
];
pub(super) const ROUTE_MUTATIONS: &[(usize, &str, &str)] = &[
    (
        0,
        "self.handle_shortcuts(ctx);",
        "self.handle_shortcuts(ctx); self.take_action();",
    ),
    (
        1,
        "std::mem::replace(&mut self.pending_action, AppAction::None)",
        "self.pending_action.clone()",
    ),
    (
        2,
        "AppAction::SaveDocument => self.handle_save_document(),",
        "AppAction::SaveDocument => self.handle_close_document(0),",
    ),
    (3, ".save_document(&mut", ".skip_document(&mut"),
];
pub(super) fn change(source: &str, from: &str, to: &str) -> String {
    assert!(source.contains(from), "mutation anchor missing: {from}");
    source.replacen(from, to, 1)
}
pub(super) fn change_last(source: &str, from: &str, to: &str) -> Result<String, String> {
    let index = source.rfind(from).ok_or("mutation anchor missing")?;
    let mut changed = source.to_owned();
    changed.replace_range(index..index + from.len(), to);
    Ok(changed)
}

pub(super) fn false_context_condition(source: &str, expected: &str) -> Result<String, String> {
    use crate::source_closure::requirement_diagnostic::file_command_route::{
        inventory::syntax::unique_method, shortcut_arbitration::tokens,
    };
    use syn::spanned::Spanned;
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;
    let method = unique_method(&syntax, "ShortcutContextResolver", "resolve")?;
    let expected = tokens(expected)?;
    let mut sites = Vec::new();
    for statement in &method.block.stmts {
        if let syn::Stmt::Expr(syn::Expr::If(branch), _) = statement {
            let range = branch.cond.span().byte_range();
            if tokens(&source[range.clone()])? == expected {
                sites.push(range);
            }
        }
    }
    let range = super::super::ast::only(sites, "context predicate mutation")?;
    let mut changed = source.to_owned();
    changed.replace_range(range, "false");
    Ok(changed)
}

#[test]
fn fixed_modal_predicate_rejects_an_invented_additional_guard() -> Result<(), String> {
    use super::super::{pins, selection};
    let bytes = super::fixed()?;
    let context = bytes.text(pins::CONTEXT)?;
    let keys = bytes.text(pins::KEYS)?;
    let shortcuts = bytes.text(pins::SHORTCUTS)?;
    let os = bytes.text(pins::OS_SETTINGS)?;
    selection::verify_sites_text(context, keys, shortcuts, os)?;
    let extra = change(
        context,
        "|| state.layout.rename_tab_group_modal.is_some()",
        "|| state.layout.rename_tab_group_modal.is_some() || state.layout.group_draft.is_some()",
    );
    assert!(matches!(
        selection::verify_sites_text(&extra, keys, shortcuts, os),
        Err(error) if error.contains("fixed AST shape differs: is_modal_active")
    ));
    Ok(())
}

#[test]
fn actual_dispatch_owner_rejects_trait_and_receiver_substitution() -> Result<(), String> {
    use super::super::{owners, pins};
    let bytes = super::fixed()?;
    let shortcuts = bytes.text(pins::SHORTCUTS)?;
    let dispatch = bytes.text(pins::DISPATCH)?;
    let document = bytes.text(pins::DOCUMENT)?;
    owners::resolved_route_text(shortcuts, dispatch, document)?;
    for replacement in ["impl ActionOps for KatanaApp {", "impl OtherApp {"] {
        let changed = change(dispatch, "impl KatanaApp {", replacement);
        assert!(owners::resolved_route_text(shortcuts, &changed, document).is_err());
    }
    Ok(())
}
