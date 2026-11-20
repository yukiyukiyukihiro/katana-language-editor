use syn::{File, Item, spanned::Spanned as _};

use super::model::FixedAstSite;
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_diagnostic::file_command_route::shortcut_arbitration::{ShortcutRule, tokens},
    requirement_reference_catalog::{model::SyntaxEvidence, source_text::SourceText},
    source_action_binding::SourceActionFact,
};

pub(super) struct Ast<'a> {
    pub(super) file: File,
    text: &'a str,
    path: &'a str,
}

impl<'a> Ast<'a> {
    pub(super) fn parse(path: &'a str, text: &'a str) -> Result<Self, String> {
        let file = syn::parse_file(text).map_err(|error| format!("{path}: {error}"))?;
        Ok(Self { file, text, path })
    }

    pub(super) fn site(
        &self,
        span: proc_macro2::Span,
        owner: &'static str,
        kind: &'static str,
    ) -> Result<FixedAstSite, String> {
        let evidence = SourceText::new(self.text, &self.file)?.evidence(span)?;
        site(self.path, self.text, owner, kind, &evidence)
    }

    pub(super) fn exact_item(
        &self,
        owner: &'static str,
        expected: &str,
    ) -> Result<FixedAstSite, String> {
        let expected = tokens(expected)?;
        let source = SourceText::new(self.text, &self.file)?;
        let mut sites = Vec::new();
        for item in &self.file.items {
            if !matches!(item, Item::Mod(_) | Item::Use(_)) {
                continue;
            }
            let evidence = source.evidence(item.span())?;
            if tokens(&evidence.raw)? == expected {
                sites.push(site(
                    self.path,
                    self.text,
                    owner,
                    "module_or_use",
                    &evidence,
                )?);
            }
        }
        only(sites, owner)
    }

    pub(super) fn check(
        &self,
        span: proc_macro2::Span,
        expected: &str,
        name: &str,
    ) -> Result<(), String> {
        let source = SourceText::new(self.text, &self.file)?;
        checked_tokens(&source.evidence(span)?.raw, expected, name)
    }
}

pub(super) fn only<T>(mut values: Vec<T>, name: &str) -> Result<T, String> {
    if values.len() != 1 {
        return Err(format!(
            "expected one AST site for {name}; got {}",
            values.len()
        ));
    }
    values
        .pop()
        .ok_or_else(|| format!("missing AST site for {name}"))
}

pub(super) fn site(
    path: &str,
    text: &str,
    owner: &'static str,
    kind: &'static str,
    evidence: &SyntaxEvidence,
) -> Result<FixedAstSite, String> {
    let span = &evidence.span;
    let raw = text
        .get(span.start..span.end)
        .ok_or("invalid AST byte span")?;
    if raw.is_empty() || raw != evidence.raw || sha256_hex(raw.as_bytes()) != evidence.sha256 {
        return Err(format!("AST excerpt does not match source bytes at {path}"));
    }
    let (start_line, start_column) = line_column(text, span.start)?;
    let (end_line, end_column) = line_column(text, span.end)?;
    Ok(FixedAstSite {
        span_domain: "kle.utf8-ast-byte-slice.v1",
        path: path.into(),
        resolved_owner: owner,
        node_kind: kind,
        file_sha256: sha256_hex(text.as_bytes()),
        bytes: span.clone(),
        start_line,
        start_column,
        end_line,
        end_column,
        excerpt_sha256: evidence.sha256.clone(),
    })
}

fn line_column(text: &str, byte: usize) -> Result<(usize, usize), String> {
    let prefix = text
        .get(..byte)
        .ok_or("AST offset does not delimit UTF-8")?;
    let tail = prefix.rsplit_once('\n').map_or(prefix, |(_, tail)| tail);
    let line = prefix.bytes().filter(|value| *value == b'\n').count() + 1;
    Ok((line, tail.chars().count()))
}

impl FixedAstSite {
    pub(super) fn matches_fact(&self, fact: &SourceActionFact) -> bool {
        self.path == fact.path
            && self.file_sha256 == fact.sha256
            && format!(
                "katana:{}:{}:{}-{}:{}",
                self.path, self.start_line, self.start_column, self.end_line, self.end_column
            ) == fact.span
    }
}

pub(super) fn rule_sites(
    text: &str,
    owner: &'static str,
    kind: &'static str,
    rule: &ShortcutRule,
) -> Result<Vec<FixedAstSite>, String> {
    rule.ordered_statements
        .iter()
        .map(|value| site(rule.path, text, owner, kind, value))
        .collect()
}

pub(super) fn checked_tokens(actual: &str, expected: &str, name: &str) -> Result<(), String> {
    if tokens(actual)? != tokens(expected)? {
        return Err(format!("fixed AST shape differs: {name}"));
    }
    Ok(())
}
