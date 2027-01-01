use syn::spanned::Spanned as _;

use super::{Ast, DISPATCH, DOCUMENT, FixedAstSite, SHORTCUTS};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::{
    unique_impl_method, unique_method,
};

pub(super) fn route_text(
    shortcuts_text: &str,
    dispatch_text: &str,
    document_text: &str,
) -> Result<Vec<FixedAstSite>, String> {
    let mut sites = dispatch_sites(dispatch_text)?;
    sites.extend(document_sites(document_text)?);
    sites.extend(shortcut_sites(shortcuts_text)?);
    Ok(sites)
}

fn dispatch_sites(dispatch_text: &str) -> Result<Vec<FixedAstSite>, String> {
    let dispatch = Ast::parse(DISPATCH, dispatch_text)?;
    let dispatch_method = unique_impl_method(&dispatch.file, "KatanaApp", None, "dispatch_action")?;
    Ok(vec![
        dispatch.site(
            dispatch_method.span(),
            "KatanaApp::dispatch_action",
            "resolved_inherent_impl_method",
        )?,
        dispatch.exact_item(
            "KatanaApp::dispatch_action::AppAction",
            "use crate::app_state::*;",
        )?,
    ])
}

fn document_sites(document_text: &str) -> Result<Vec<FixedAstSite>, String> {
    let document = Ast::parse(DOCUMENT, document_text)?;
    let document_method = unique_impl_method(
        &document.file,
        "KatanaApp",
        Some("DocumentOps"),
        "handle_save_document",
    )?;
    Ok(vec![
        document.site(
            document_method.span(),
            "DocumentOps for KatanaApp::handle_save_document",
            "resolved_trait_impl_method",
        )?,
        document.exact_item(
            "DocumentOps for KatanaApp::handle_save_document::DocumentOps",
            "pub(crate) use super::document_contract::DocumentOps;",
        )?,
    ])
}

fn shortcut_sites(shortcuts_text: &str) -> Result<Vec<FixedAstSite>, String> {
    let shortcuts = Ast::parse(SHORTCUTS, shortcuts_text)?;
    let shortcut_method = unique_method(&shortcuts.file, "KatanaApp", "handle_shortcuts")?;
    let mut sites = vec![shortcuts.site(
        shortcut_method.span(),
        "KatanaApp::handle_shortcuts",
        "resolved_receiver_method",
    )?];
    sites.extend(shortcut_import_sites(&shortcuts)?);
    Ok(sites)
}

fn shortcut_import_sites(shortcuts: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    Ok(vec![
        shortcuts.exact_item(
            "KatanaApp::handle_shortcuts::KatanaApp",
            "use crate::shell::KatanaApp;",
        )?,
        shortcuts.exact_item(
            "KatanaApp::handle_shortcuts::ShortcutKeyOps",
            "use super::shortcut_keys::ShortcutKeyOps;",
        )?,
        shortcuts.exact_item(
            "KatanaApp::handle_shortcuts::ShortcutContextResolver",
            "use crate::state::shortcut_context::{ShortcutContext, ShortcutContextResolver};",
        )?,
    ])
}
