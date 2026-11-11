use std::collections::BTreeMap;

use syn::visit::Visit;

use super::super::{ExternalDefinition, REQUIRED, lock::LockPackage};
use super::{archive, definition::DependencyDefinitionVisitor};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::source_text::SourceText,
    source_anchor::typed_context::{self, TypedAnchor},
};

pub(in crate::source_closure::external_ui_dependency) fn collect(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<BTreeMap<String, ExternalDefinition>, String> {
    let mut definitions = BTreeMap::new();
    for (path, bytes) in archive::rust_sources_from_archive(archive_bytes, package)? {
        for (symbol, definition) in file_definitions(&path, &bytes)? {
            if definitions.insert(symbol.clone(), definition).is_some() {
                return Err(format!("ambiguous authenticated egui definition: {symbol}"));
            }
        }
    }
    Ok(definitions)
}

fn file_definitions(path: &str, bytes: &[u8]) -> Result<Vec<(String, ExternalDefinition)>, String> {
    let source = std::str::from_utf8(bytes).map_err(|error| format!("{path}: {error}"))?;
    let syntax = syn::parse_file(source).map_err(|error| format!("{path}: {error}"))?;
    let required = required_spans(&syntax)?;
    if required.is_empty() {
        return Ok(Vec::new());
    }
    let text = SourceText::new(source, &syntax)?;
    let anchors = typed_context::collect(source)?;
    let digest = sha256_hex(bytes);
    required
        .into_iter()
        .map(|(symbol, span)| {
            let syntax = text.evidence(span)?;
            let anchor = matching_anchor(&anchors, &syntax.span, symbol)?;
            Ok((
                symbol.into(),
                ExternalDefinition {
                    path: format!("egui/{path}"),
                    file_sha256: digest.clone(),
                    anchor: anchor.clone(),
                },
            ))
        })
        .collect()
}

fn required_spans(syntax: &syn::File) -> Result<Vec<(&'static str, proc_macro2::Span)>, String> {
    let mut visitor = DependencyDefinitionVisitor::default();
    visitor.visit_file(syntax);
    if let Some(symbol) = visitor.duplicate_required.first() {
        return Err(format!("ambiguous authenticated egui definition: {symbol}"));
    }
    Ok(REQUIRED
        .iter()
        .filter_map(|symbol| visitor.spans.get(*symbol).map(|span| (*symbol, *span)))
        .collect())
}

fn matching_anchor<'a>(
    anchors: &'a [TypedAnchor],
    span: &crate::source_closure::requirement_reference_catalog::model::Span,
    symbol: &str,
) -> Result<&'a TypedAnchor, String> {
    let mut matching = anchors.iter().filter(|anchor| anchor.syntax.span == *span);
    let anchor = matching
        .next()
        .ok_or_else(|| format!("missing typed egui definition: {symbol}"))?;
    if matching.next().is_some() {
        return Err(format!("ambiguous typed egui definition: {symbol}"));
    }
    Ok(anchor)
}
