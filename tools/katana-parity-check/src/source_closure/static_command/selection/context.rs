use syn::spanned::Spanned as _;

use super::super::{ast::Ast, model::FixedAstSite};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::unique_method;

pub(super) fn collect(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    CONTEXT_PREDICATES
        .into_iter()
        .map(|(name, expected)| collect_predicate(ast, name, expected))
        .collect()
}

fn collect_predicate(
    ast: &Ast<'_>,
    name: &'static str,
    expected: &str,
) -> Result<FixedAstSite, String> {
    let method = unique_method(&ast.file, "ShortcutContextResolver", name)?;
    ast.check(method.block.span(), expected, name)?;
    ast.site(method.span(), name, "context_predicate_method")
}

const CONTEXT_PREDICATES: [(&str, &str); 4] = [
    (
        "is_recording",
        "{ ctx.memory(|mem| { mem.data.get_temp::<String>(egui::Id::new(\"recording_shortcut_id\")).is_some_and(|s| !s.is_empty()) }) }",
    ),
    (
        "is_modal_active",
        "{ state.command_palette.is_open || state.layout.show_search_modal || state.layout.create_fs_node_modal.is_some() || state.layout.rename_modal.is_some() || state.layout.delete_modal.is_some() || state.layout.pending_close_confirm.is_some() || state.layout.rename_tab_group_modal.is_some() }",
    ),
    (
        "is_editor_focused",
        "{ let Some(doc) = state.active_document() else { return false; }; let workspace_root = state.workspace.data.as_ref().map(|ws| ws.root.as_path()); let editor_id = crate::editor_undo::EditorUndoIdentity::text_edit_id(workspace_root, &doc.path); ctx.memory(|mem| mem.focused().is_some_and(|id| id == editor_id)) }",
    ),
    ("is_preview_focused", "{ state.layout.show_slideshow }"),
];
