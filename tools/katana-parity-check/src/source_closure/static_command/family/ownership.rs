use syn::{Item, spanned::Spanned};

use super::super::{ast::Ast, pins};

pub(super) fn verify(text: &str) -> Result<(), String> {
    let ast = Ast::parse(pins::FILE_COMMANDS, text)?;
    let uses = [
        "use super::{CommandGroup, CommandInventoryItem};",
        "use crate::app_state::AppAction;",
        "use crate::i18n::I18nOps;",
        "use crate::state::shortcut_context::ShortcutContext;",
    ];
    if ast.file.items.len() != uses.len() + 2 {
        return Err("foreign or duplicate FileCommands owner declaration".into());
    }
    for expected in uses {
        ast.exact_item("FileCommands imports", expected)?;
    }
    for item in &ast.file.items {
        match item {
            Item::Use(_) => (),
            Item::Struct(item) => ast.check(item.span(), "pub struct FileCommands;", "producer")?,
            Item::Impl(item) => verify_impl(&ast, item)?,
            _ => return Err("unknown FileCommands owner item".into()),
        }
    }
    Ok(())
}

fn verify_impl(ast: &Ast<'_>, item: &syn::ItemImpl) -> Result<(), String> {
    if item.trait_.is_some()
        || !item.attrs.is_empty()
        || item.items.len() != 1
        || !item.generics.params.is_empty()
        || item.generics.where_clause.is_some()
        || item.unsafety.is_some()
        || item.modifiers.defaultness.is_some()
    {
        return Err("foreign FileCommands impl shape".into());
    }
    ast.check(item.self_ty.span(), "FileCommands", "producer impl owner")?;
    let [syn::ImplItem::Fn(method)] = item.items.as_slice() else {
        return Err("unknown FileCommands get implementation".into());
    };
    if !method.attrs.is_empty() {
        return Err("conditional FileCommands get".into());
    }
    ast.check(
        method.sig.span(),
        "fn get() -> Vec<CommandInventoryItem>",
        "get signature",
    )?;
    ast.check(method.vis.span(), "pub", "get visibility")
}
