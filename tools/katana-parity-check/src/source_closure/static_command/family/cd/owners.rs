use super::{
    legacy::{ast::Ast, model::FixedAstSite},
    source::{self, Sources},
    specs,
};
use std::collections::BTreeSet;
use syn::{Item, spanned::Spanned as _};

mod imports;
mod modules;

pub(super) fn derive(sources: &impl Sources) -> Result<Vec<FixedAstSite>, String> {
    let paths = specs::all()
        .iter()
        .map(|spec| spec.path)
        .collect::<BTreeSet<_>>();
    let mut result = Vec::new();
    for path in paths {
        result.extend(verify_imports(&source::ast(sources, path)?, path)?);
    }
    result.extend(modules::derive(sources)?);
    Ok(result)
}

fn verify_imports(ast: &Ast<'_>, path: &str) -> Result<Vec<FixedAstSite>, String> {
    let actual = ast
        .file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Use(value) => Some(value),
            _ => None,
        })
        .collect::<Vec<_>>();
    let expected = imports::expected(path)?;
    if actual.len() != expected.len() {
        return Err(format!("foreign owner imports: {path}"));
    }
    for (item, expected) in actual.iter().zip(expected) {
        if !item.attrs.is_empty() {
            return Err("conditional owner import".into());
        }
        let site = ast.exact_item("family_owner", expected)?;
        let text = ast.site(item.span(), "family_owner", "owner_import")?;
        if site.bytes != text.bytes {
            return Err("owner import order differs".into());
        }
    }
    reject_shadow_definitions(ast, path)?;
    expected
        .iter()
        .map(|item| ast.exact_item("family_owner", item))
        .collect()
}

fn reject_shadow_definitions(ast: &Ast<'_>, path: &str) -> Result<(), String> {
    for item in &ast.file.items {
        let name = match item {
            Item::Struct(value) => Some(value.ident.to_string()),
            Item::Enum(value) => Some(value.ident.to_string()),
            Item::Type(value) => Some(value.ident.to_string()),
            Item::Trait(value) => Some(value.ident.to_string()),
            Item::Mod(value) => Some(value.ident.to_string()),
            _ => None,
        };
        if let Some(name) = name
            && allowed_local(item, path) != Some(name.as_str())
            && CANONICAL.contains(&name.as_str())
        {
            return Err(format!("shadowed canonical owner: {name}"));
        }
    }
    Ok(())
}

const CANONICAL: &[&str] = &[
    "KatanaApp",
    "AppAction",
    "DocumentOps",
    "WorkspaceOps",
    "ActionOps",
    "FileOpenOps",
    "DocCloseOps",
    "WorkspaceOpenHandlersOps",
    "WorkspaceOpenSessionOps",
];

fn allowed_local(item: &Item, path: &str) -> Option<&'static str> {
    match item {
        Item::Struct(value)
            if matches!(value.fields, syn::Fields::Unit)
                && value.generics.params.is_empty()
                && value.attrs.is_empty() =>
        {
            modules::local_type(path)
        }
        Item::Trait(value) if value.attrs.is_empty() && value.generics.params.is_empty() => {
            match path {
                "crates/katana-ui/src/app/workspace/mod.rs" => Some("WorkspaceOps"),
                "crates/katana-ui/src/app/doc_close.rs" => Some("DocCloseOps"),
                "crates/katana-ui/src/app/action/mod.rs" => Some("ActionOps"),
                _ => None,
            }
        }
        _ => None,
    }
}
