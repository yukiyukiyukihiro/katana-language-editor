use syn::spanned::Spanned as _;

use super::{
    ast::{Ast, checked_tokens},
    model::{
        BindingPolicy, ConditionalWinner, FixedAstSite, InventoryProducer, OrderPolicy,
        SelectionCondition, SelectionProgramProof,
    },
    pins,
    source::VerifiedSourceBytes,
};
use crate::source_closure::{
    requirement_diagnostic::file_command_route::{
        inventory::syntax::unique_method, shortcut_arbitration,
    },
    requirement_reference_catalog::source_text::SourceText,
};

mod command_loop;
mod context;
mod parsing;
#[path = "selection_rules.rs"]
mod rules;

pub(super) fn derive(
    bytes: &VerifiedSourceBytes,
    inventory: Vec<InventoryProducer>,
) -> Result<SelectionProgramProof, String> {
    let context = bytes.text(pins::CONTEXT)?;
    let keys = bytes.text(pins::KEYS)?;
    let shortcuts = bytes.text(pins::SHORTCUTS)?;
    derive_text(
        context,
        keys,
        shortcuts,
        bytes.text(pins::OS_SETTINGS)?,
        inventory,
    )
}

pub(super) fn derive_text(
    context: &str,
    keys: &str,
    shortcuts: &str,
    os_settings: &str,
    inventory: Vec<InventoryProducer>,
) -> Result<SelectionProgramProof, String> {
    let sites = collect_sites_text(context, keys, shortcuts, os_settings)?;
    Ok(SelectionProgramProof {
        winner: conditional_winner(),
        binding_policy: BindingPolicy::CurrentOsOverrideReplacesDefaults,
        order_policy: OrderPolicy::DescendingMaxEffectivePlusSeparatedPartsThenInventoryOrder,
        inventory,
        sites,
    })
}

pub(super) fn collect_sites_text(
    context: &str,
    keys: &str,
    shortcuts: &str,
    os_settings: &str,
) -> Result<std::collections::BTreeMap<&'static str, Vec<FixedAstSite>>, String> {
    let proof = shortcut_arbitration::capture_text(context, keys, shortcuts)?;
    let mut sites = rules::shared_sites(context, keys, shortcuts, &proof)?;
    let verified = verify_sites_text(context, keys, shortcuts, os_settings)?;
    sites.insert("selection_loop", verified.0);
    sites.insert("context_predicates", verified.1);
    sites.insert("shortcut_parsing", verified.2);
    sites.insert("os_binding_map", verified.3);
    Ok(sites)
}

type VerifiedSelectionSites = (
    Vec<FixedAstSite>,
    Vec<FixedAstSite>,
    Vec<FixedAstSite>,
    Vec<FixedAstSite>,
);

pub(super) fn verify_sites_text(
    context: &str,
    keys: &str,
    shortcuts: &str,
    os_settings: &str,
) -> Result<VerifiedSelectionSites, String> {
    let shortcuts_ast = Ast::parse(pins::SHORTCUTS, shortcuts)?;
    let context_ast = Ast::parse(pins::CONTEXT, context)?;
    let keys_ast = Ast::parse(pins::KEYS, keys)?;
    Ok((
        loop_sites(&shortcuts_ast)?,
        context_predicates(&context_ast)?,
        parse_sites(&keys_ast)?,
        os_sites(os_settings)?,
    ))
}

fn conditional_winner() -> ConditionalWinner {
    use SelectionCondition::*;
    ConditionalWinner::RequiresAll([
        NotRecording,
        ContextAllowsGlobal,
        ActiveDocument,
        EffectiveBindingParses,
        NotReservedByEditor,
        ConsumedBeforeAnyOtherCommandWins,
        PendingNotOverwrittenBeforeTake,
    ])
}

fn loop_sites(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    command_loop::collect(ast)
}

fn context_predicates(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    context::collect(ast)
}

fn parse_sites(ast: &Ast<'_>) -> Result<Vec<FixedAstSite>, String> {
    parsing::collect(ast)
}

pub(super) fn os_sites(text: &str) -> Result<Vec<FixedAstSite>, String> {
    let ast = Ast::parse(pins::OS_SETTINGS, text)?;
    let name = "ShortcutSettings::current_os_bindings";
    let method = unique_method(&ast.file, "ShortcutSettings", "current_os_bindings")?;
    let source = SourceText::new(text, &ast.file)?;
    checked_tokens(
        &source.evidence(method.block.span())?.raw,
        r#"{
        let os = std::env::consts::OS;
        match os {
            "macos" => &self.macos,
            "windows" => &self.windows,
            _ => &self.linux,
        }
    }"#,
        name,
    )?;
    method
        .block
        .stmts
        .iter()
        .map(|stmt| ast.site(stmt.span(), name, "os_lookup_statement"))
        .collect()
}
