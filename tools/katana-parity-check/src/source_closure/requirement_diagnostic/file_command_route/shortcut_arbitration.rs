use std::path::Path;

use proc_macro2::TokenStream;
use serde::Serialize;
use syn::{Block, File, spanned::Spanned};

use super::{inventory::syntax::unique_method, read_and_verify};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
};

#[path = "shortcut_dispatch.rs"]
pub(in crate::source_closure) mod shortcut_dispatch;

pub(super) const CONTEXT: &str = "crates/katana-ui/src/state/shortcut_context.rs";
pub(super) const KEYS: &str = "crates/katana-ui/src/shell_ui/shortcut_keys.rs";

const PRIORITY: &[&str] = &[
    "if Self::is_recording(ctx) { return ShortcutContext::Recording; }",
    "if Self::is_modal_active(state) { return ShortcutContext::Modal; }",
    "if Self::is_editor_focused(state, ctx) { return ShortcutContext::Editor; }",
    "if Self::is_preview_focused(state) { return ShortcutContext::Preview; }",
    "ShortcutContext::Global",
];
const ALLOW: &[&str] = &["match active_context {
    ShortcutContext::Recording => false,
    ShortcutContext::Modal => { command_context == ShortcutContext::Modal }
    other => command_context == ShortcutContext::Global || command_context == other,
}"];
const RESERVATION: &[&str] = &[
    "let key = shortcut.logical_key;",
    "let modifiers = shortcut.modifiers;",
    "if matches!(key, egui::Key::ArrowUp | egui::Key::ArrowDown | egui::Key::ArrowLeft |
        egui::Key::ArrowRight | egui::Key::Backspace | egui::Key::Delete |
        egui::Key::Enter | egui::Key::Tab) { return true; }",
    "if !modifiers.command { return false; }",
    "if key == egui::Key::V && modifiers.shift && !modifiers.alt { return false; }",
    "matches!(key, egui::Key::A | egui::Key::B | egui::Key::C | egui::Key::I | egui::Key::K |
        egui::Key::U | egui::Key::V | egui::Key::X | egui::Key::Y | egui::Key::Z)",
];

#[derive(Serialize)]
pub(in crate::source_closure) struct ShortcutArbitration {
    pub(in crate::source_closure) context_priority: ShortcutRule,
    pub(in crate::source_closure) context_eligibility: ShortcutRule,
    pub(in crate::source_closure) editor_reservation: ShortcutRule,
    pub(in crate::source_closure) dispatch: shortcut_dispatch::ShortcutDispatch,
}

#[derive(Serialize)]
pub(in crate::source_closure) struct ShortcutRule {
    requirement_ids: &'static [&'static str],
    pub(in crate::source_closure) path: &'static str,
    file_sha256: String,
    pub(in crate::source_closure) ordered_statements: Vec<SyntaxEvidence>,
}

pub(super) fn capture(root: &Path, shortcuts: &str) -> Result<ShortcutArbitration, String> {
    let context = fixed_text(root, CONTEXT)?;
    let keys = fixed_text(root, KEYS)?;
    capture_text(&context, &keys, shortcuts)
}

pub(super) fn fixed_text(root: &Path, path: &str) -> Result<String, String> {
    String::from_utf8(read_and_verify(root, path)?).map_err(|error| error.to_string())
}

pub(in crate::source_closure) fn capture_text(
    context: &str,
    keys: &str,
    shortcuts: &str,
) -> Result<ShortcutArbitration, String> {
    let context = FixedSource::parse(CONTEXT, context, "ShortcutContextResolver")?;
    let keys = FixedSource::parse(KEYS, keys, "ShortcutKeyOps")?;
    Ok(ShortcutArbitration {
        context_priority: context.rule("resolve", PRIORITY, &["shortcut.priority"])?,
        context_eligibility: context.rule(
            "context_allows",
            ALLOW,
            &["shortcut.command-inventory-family"],
        )?,
        editor_reservation: keys.rule(
            "editor_keeps_shortcut",
            RESERVATION,
            &[
                "shortcut.text-entry-reservation",
                "shortcut.image-paste-exception",
            ],
        )?,
        dispatch: shortcut_dispatch::capture(shortcuts)?,
    })
}

struct FixedSource<'a> {
    path: &'static str,
    text: &'a str,
    owner: &'static str,
    syntax: File,
}

impl<'a> FixedSource<'a> {
    fn parse(path: &'static str, text: &'a str, owner: &'static str) -> Result<Self, String> {
        let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
        Ok(Self {
            path,
            text,
            owner,
            syntax,
        })
    }

    fn rule(
        &self,
        method: &str,
        expected: &[&str],
        requirement_ids: &'static [&'static str],
    ) -> Result<ShortcutRule, String> {
        let source = SourceText::new(self.text, &self.syntax)?;
        let method_source = unique_method(&self.syntax, self.owner, method)?;
        let statements = ordered_statements(&source, &method_source.block)?;
        rule(
            self.path,
            self.text,
            method,
            statements,
            expected,
            requirement_ids,
        )
    }
}

pub(in crate::source_closure) fn ordered_statements(
    source: &SourceText<'_>,
    block: &Block,
) -> Result<Vec<SyntaxEvidence>, String> {
    block
        .stmts
        .iter()
        .map(|statement| source.evidence(statement.span()))
        .collect()
}

pub(super) fn rule(
    path: &'static str,
    text: &str,
    name: &str,
    ordered_statements: Vec<SyntaxEvidence>,
    expected: &[&str],
    requirement_ids: &'static [&'static str],
) -> Result<ShortcutRule, String> {
    verify_statements(path, name, &ordered_statements, expected)?;
    Ok(ShortcutRule {
        requirement_ids,
        path,
        file_sha256: sha256_hex(text.as_bytes()),
        ordered_statements,
    })
}

fn verify_statements(
    path: &str,
    method: &str,
    actual: &[SyntaxEvidence],
    expected: &[&str],
) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!("shortcut statement count differs: {path} {method}"));
    }
    for (actual, expected) in actual.iter().zip(expected) {
        if tokens(&actual.raw)? != tokens(expected)? {
            return Err(format!(
                "shortcut statement differs: {path} {method}: {expected}"
            ));
        }
    }
    Ok(())
}

pub(in crate::source_closure) fn tokens(text: &str) -> Result<String, String> {
    text.parse::<TokenStream>()
        .map(|tokens| tokens.to_string())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "shortcut_arbitration_tests.rs"]
mod tests;
