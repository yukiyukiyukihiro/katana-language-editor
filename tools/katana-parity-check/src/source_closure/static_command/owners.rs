use syn::{Fields, Item, spanned::Spanned as _};

use super::{
    ast::{Ast, only},
    model::FixedAstSite,
    pins::{
        APP_SETTINGS, APP_STATE, CONFIG, DISPATCH, DOCUMENT, DOCUMENT_CONTRACT, ITEM_TYPES,
        SETTINGS_SERVICE, SHELL_TYPES, SHORTCUTS,
    },
    source::VerifiedSourceBytes,
};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::syntax::unique_method;

#[path = "owner_links.rs"]
mod links;
#[path = "owners/resolved.rs"]
mod resolved;
use links::{ACTION_LINKS, FRAME_LINKS, SETTINGS_LINKS};

pub(super) fn derive(bytes: &VerifiedSourceBytes) -> Result<Vec<FixedAstSite>, String> {
    let mut sites = ACTION_LINKS
        .iter()
        .chain(FRAME_LINKS)
        .chain(SETTINGS_LINKS)
        .map(|&(path, owner, expected)| bytes.ast(path)?.exact_item(owner, expected))
        .collect::<Result<Vec<_>, _>>()?;
    sites.extend(field_sites(bytes)?);
    sites.push(settings_accessor(bytes)?);
    sites.push(save_contract(bytes)?);
    sites.extend(resolved_route_methods(bytes)?);
    Ok(sites)
}

fn resolved_route_methods(bytes: &VerifiedSourceBytes) -> Result<Vec<FixedAstSite>, String> {
    resolved_route_text(
        bytes.text(SHORTCUTS)?,
        bytes.text(DISPATCH)?,
        bytes.text(DOCUMENT)?,
    )
}

pub(super) fn resolved_route_text(
    shortcuts_text: &str,
    dispatch_text: &str,
    document_text: &str,
) -> Result<Vec<FixedAstSite>, String> {
    resolved::route_text(shortcuts_text, dispatch_text, document_text)
}

fn field_sites(bytes: &VerifiedSourceBytes) -> Result<Vec<FixedAstSite>, String> {
    [
        (SHELL_TYPES, "KatanaApp", "state", "AppState"),
        (SHELL_TYPES, "KatanaApp", "pending_action", "AppAction"),
        (APP_STATE, "AppState", "config", "ConfigState"),
        (CONFIG, "ConfigState", "settings", "SettingsService"),
        (
            SETTINGS_SERVICE,
            "SettingsService",
            "settings",
            "AppSettings",
        ),
        (APP_SETTINGS, "AppSettings", "shortcuts", "ShortcutSettings"),
        (ITEM_TYPES, "CommandInventoryItem", "action", "AppAction"),
        (
            ITEM_TYPES,
            "CommandInventoryItem",
            "is_available",
            "fn(&AppState) -> bool",
        ),
    ]
    .into_iter()
    .map(|(path, owner, field, ty)| field_site(bytes.ast(path)?, owner, field, ty))
    .collect()
}

fn field_site(
    ast: Ast<'_>,
    owner: &'static str,
    name: &str,
    ty: &str,
) -> Result<FixedAstSite, String> {
    let fields = named_fields(&ast, owner)?;
    let field = only(
        fields
            .named
            .iter()
            .filter(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
            .collect(),
        name,
    )?;
    ast.check(field.ty.span(), ty, name)?;
    ast.site(field.span(), owner, "named_field")
}

fn named_fields<'a>(ast: &'a Ast<'_>, owner: &str) -> Result<&'a syn::FieldsNamed, String> {
    let item = only(
        ast.file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Struct(item) if item.ident == owner => Some(item),
                _ => None,
            })
            .collect(),
        owner,
    )?;
    match &item.fields {
        Fields::Named(fields) => Ok(fields),
        _ => Err(format!("missing named fields: {owner}")),
    }
}

fn settings_accessor(bytes: &VerifiedSourceBytes) -> Result<FixedAstSite, String> {
    let ast = bytes.ast(SETTINGS_SERVICE)?;
    let method = unique_method(&ast.file, "SettingsService", "settings")?;
    let name = "SettingsService::settings";
    ast.check(
        method.span(),
        "pub fn settings(&self) -> &AppSettings { &self.settings }",
        name,
    )?;
    ast.site(method.span(), name, "impl_method")
}

fn save_contract(bytes: &VerifiedSourceBytes) -> Result<FixedAstSite, String> {
    let ast = bytes.ast(DOCUMENT_CONTRACT)?;
    let owner = only(
        ast.file
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Trait(item) if item.ident == "DocumentOps" => Some(item),
                _ => None,
            })
            .collect(),
        "DocumentOps",
    )?;
    let method = only(
        owner
            .items
            .iter()
            .filter_map(|item| match item {
                syn::TraitItem::Fn(item) if item.sig.ident == "handle_save_document" => Some(item),
                _ => None,
            })
            .collect(),
        "DocumentOps::handle_save_document",
    )?;
    ast.site(
        method.span(),
        "DocumentOps::handle_save_document",
        "trait_method",
    )
}
