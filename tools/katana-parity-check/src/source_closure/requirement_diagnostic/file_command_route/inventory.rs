use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use syn::{Expr, ExprStruct, Member, Stmt, spanned::Spanned};

use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};

#[path = "inventory_syntax.rs"]
pub(in crate::source_closure) mod syntax;
use syntax::{extension, extension_statements, unique_method};
#[path = "inventory_wire.rs"]
mod wire;

const DIRECTORY: &str = "crates/katana-ui/src/state/command_inventory";
const FIXED_MODULE_COUNT: usize = 5;
const FIXED_COMMAND_COUNT: usize = 47;
const FIELDS: [&str; 7] = [
    "id",
    "action",
    "group",
    "context",
    "label",
    "is_available",
    "default_shortcuts",
];

#[derive(Serialize)]
pub(in crate::source_closure) struct CommandInventoryEvidence {
    inventory_path: &'static str,
    inventory_sha256: String,
    pub(in crate::source_closure) registrations: Vec<Registration>,
}

impl CommandInventoryEvidence {
    pub(super) fn actions(&self) -> impl Iterator<Item = Result<(&str, &str), String>> {
        self.registrations
            .iter()
            .flat_map(|registration| &registration.commands)
            .map(|command| {
                let action = command
                    .fields
                    .get("action")
                    .ok_or("missing command action")?;
                Ok((command.id.as_str(), action.raw.as_str()))
            })
    }
}

pub(in crate::source_closure) struct Registration {
    pub(in crate::source_closure) path: String,
    pub(in crate::source_closure) owner: String,
    file_sha256: String,
    pub(in crate::source_closure) inventory_extension: SyntaxEvidence,
    pub(in crate::source_closure) commands: Vec<Command>,
}

#[derive(Serialize)]
pub(in crate::source_closure) struct Command {
    pub(in crate::source_closure) id: String,
    pub(in crate::source_closure) source: SyntaxEvidence,
    pub(in crate::source_closure) fields: BTreeMap<String, SyntaxEvidence>,
}

pub(in crate::source_closure) fn capture(
    inventory: &str,
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Result<CommandInventoryEvidence, String> {
    let syntax = syn::parse_file(inventory).map_err(|error| error.to_string())?;
    let source = SourceText::new(inventory, &syntax)?;
    let method = unique_method(&syntax, "CommandInventory", "all")?;
    let mut registrations = Vec::new();
    let mut modules = BTreeSet::new();
    for statement in extension_statements(&method.block.stmts)? {
        let (module, owner, span) = extension(statement)?;
        if !modules.insert(module.clone()) {
            return Err(format!("duplicate command inventory module: {module}"));
        }
        registrations.push(registration(
            &mut read,
            &module,
            &owner,
            source.evidence(span)?,
        )?);
    }
    verify_population(&registrations)?;
    Ok(CommandInventoryEvidence {
        inventory_path: super::INVENTORY,
        inventory_sha256: sha256_hex(inventory.as_bytes()),
        registrations,
    })
}

fn verify_population(registrations: &[Registration]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    if registrations.len() != FIXED_MODULE_COUNT
        || !registrations
            .iter()
            .flat_map(|source| &source.commands)
            .all(|command| ids.insert(&command.id))
        || ids.len() != FIXED_COMMAND_COUNT
    {
        return Err("fixed command inventory population differs".into());
    }
    Ok(())
}

fn registration(
    read: &mut impl FnMut(&str) -> Result<String, String>,
    module: &str,
    owner: &str,
    inventory_extension: SyntaxEvidence,
) -> Result<Registration, String> {
    let path = format!("{DIRECTORY}/{module}.rs");
    let text = read(&path)?;
    let syntax = syn::parse_file(&text).map_err(|error| error.to_string())?;
    let source = SourceText::new(&text, &syntax)?;
    let method = unique_method(&syntax, owner, "get")?;
    Ok(Registration {
        path,
        owner: owner.into(),
        file_sha256: sha256_hex(text.as_bytes()),
        inventory_extension,
        commands: commands(&method.block.stmts, &source)?,
    })
}

fn commands(statements: &[Stmt], source: &SourceText<'_>) -> Result<Vec<Command>, String> {
    let [Stmt::Expr(Expr::Macro(vector), None)] = statements else {
        return Err("command producer must return the fixed source vector".into());
    };
    if !vector.mac.path.is_ident("vec") {
        return Err("command producer uses an unsupported macro".into());
    }
    vector
        .mac
        .parse_body_with(
            syn::punctuated::Punctuated::<ExprStruct, syn::Token![,]>::parse_terminated,
        )
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|entry| command(&entry, source))
        .collect()
}

fn command(entry: &ExprStruct, source: &SourceText<'_>) -> Result<Command, String> {
    if !entry.path.is_ident("CommandInventoryItem")
        || entry.rest.is_some()
        || !entry.attrs.is_empty()
    {
        return Err("unexpected fixed command declaration".into());
    }
    let mut fields = BTreeMap::new();
    let mut id = None;
    for field in &entry.fields {
        let name = field_name(&field.member)?;
        if fields.contains_key(&name) {
            return Err(format!("unsupported or duplicate command field: {name}"));
        }
        if name == "id" {
            id = Some(literal_id(&field.expr)?);
        }
        fields.insert(name, source.evidence(field.expr.span())?);
    }
    if fields.len() != FIELDS.len() {
        return Err("command declaration is missing required source fields".into());
    }
    Ok(Command {
        id: id.ok_or("missing command id")?,
        source: source.evidence(entry.span())?,
        fields,
    })
}

fn field_name(member: &Member) -> Result<String, String> {
    let Member::Named(name) = member else {
        return Err("command field is unnamed".into());
    };
    let name = name.to_string();
    if !FIELDS.contains(&name.as_str()) {
        return Err(format!("unsupported command field: {name}"));
    }
    Ok(name)
}

fn literal_id(expression: &Expr) -> Result<String, String> {
    match expression {
        Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(value),
            ..
        }) if !value.value().is_empty() => Ok(value.value()),
        _ => Err("fixed command id is not a non-empty string literal".into()),
    }
}

#[cfg(test)]
#[path = "inventory_tests.rs"]
mod tests;
