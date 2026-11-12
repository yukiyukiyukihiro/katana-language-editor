use std::collections::{BTreeMap, BTreeSet};
use syn::visit::Visit;

use super::super::super::edge_model::{
    ExternalUiDirectSemanticEdge, ExternalUiSymbolSpan, SourceFileHash,
};
use super::super::super::fingerprint::sha256_hex;
use super::super::{REQUIRED, lock::LockPackage};
use super::definition::{self, DependencyDefinitionVisitor};
use super::semantic;

#[path = "pipeline/validation.rs"]
mod validation;

pub(super) type DependencySourceEvidence = (
    Vec<SourceFileHash>,
    Vec<String>,
    Vec<ExternalUiSymbolSpan>,
    Vec<ExternalUiDirectSemanticEdge>,
    Vec<String>,
);

type ParsedSourceEvidence = (
    Vec<SourceFileHash>,
    BTreeSet<String>,
    Vec<ExternalUiSymbolSpan>,
    Vec<ExternalUiDirectSemanticEdge>,
);

pub(in crate::source_closure::external_ui_dependency) fn dependency_sources(
    root: &std::path::Path,
    archive_path: &std::path::Path,
    lock: &LockPackage,
) -> DependencySourceEvidence {
    let mut unresolved = Vec::new();
    let Some((checksum, archive_hashes)) =
        validation::verified_archive_hashes(root, archive_path, lock, &mut unresolved)
    else {
        return empty_source_evidence(unresolved);
    };
    let sources =
        validation::source_bytes(root, &archive_hashes, checksum.as_ref(), &mut unresolved);
    if !unresolved.is_empty() {
        return empty_source_evidence(unresolved);
    }
    finish_source_evidence(sources, unresolved)
}

pub(in crate::source_closure::external_ui_dependency) fn captured_dependency_sources(
    archive: &[u8],
    lock: &LockPackage,
) -> Result<DependencySourceEvidence, String> {
    let sources = super::archive::rust_sources_from_archive(archive, lock)?;
    Ok(finish_source_evidence(sources, Vec::new()))
}

fn finish_source_evidence(
    sources: BTreeMap<String, Vec<u8>>,
    mut unresolved: Vec<String>,
) -> DependencySourceEvidence {
    let (files, symbols, symbol_spans, direct_semantic_edges) =
        parse_sources(sources, &mut unresolved);
    for required in REQUIRED {
        if !symbols.contains(required) {
            unresolved.push(format!("missing exact egui definition: {required}"));
        }
    }
    (
        files,
        symbols.into_iter().collect(),
        symbol_spans,
        direct_semantic_edges,
        unresolved,
    )
}

fn empty_source_evidence(unresolved: Vec<String>) -> DependencySourceEvidence {
    (Vec::new(), Vec::new(), Vec::new(), Vec::new(), unresolved)
}

pub(super) fn parse_sources(
    sources: BTreeMap<String, Vec<u8>>,
    unresolved: &mut Vec<String>,
) -> ParsedSourceEvidence {
    let mut files = Vec::new();
    let mut symbols = BTreeSet::new();
    let mut symbol_spans = Vec::new();
    let mut parsed = Vec::new();
    for (relative, bytes) in sources {
        let Some((file, source_file, found, spans)) =
            parse_source_entry(&relative, &bytes, unresolved)
        else {
            continue;
        };
        files.push(source_file);
        symbols.extend(found);
        symbol_spans.extend(spans);
        parsed.push((relative, file));
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    symbol_spans.sort_by(|a, b| (&a.symbol, &a.span).cmp(&(&b.symbol, &b.span)));
    let mut direct_semantic_edges = semantic::collect(&parsed);
    direct_semantic_edges.extend(super::cursor_entry::direct_calls::collect(&files));
    semantic::sort_edges(&mut direct_semantic_edges);
    (files, symbols, symbol_spans, direct_semantic_edges)
}

type ParsedSource = (
    syn::File,
    SourceFileHash,
    Vec<String>,
    Vec<ExternalUiSymbolSpan>,
);

fn parse_source_entry(
    relative: &str,
    bytes: &[u8],
    unresolved: &mut Vec<String>,
) -> Option<ParsedSource> {
    let file = parse_source_file(relative, bytes, unresolved)?;
    let (found, spans) = collect_definitions(&file, relative);
    Some((
        file,
        SourceFileHash {
            path: format!("egui/{relative}"),
            sha256: sha256_hex(bytes),
        },
        found,
        spans,
    ))
}

fn parse_source_file(
    relative: &str,
    bytes: &[u8],
    unresolved: &mut Vec<String>,
) -> Option<syn::File> {
    let source = match std::str::from_utf8(bytes) {
        Ok(source) => source,
        Err(error) => {
            unresolved.push(format!(
                "egui source file is not UTF-8: {relative}: {error}"
            ));
            return None;
        }
    };
    match syn::parse_file(source) {
        Ok(file) => Some(file),
        Err(error) => {
            unresolved.push(format!(
                "egui source AST parse failure: {relative}: {error}"
            ));
            None
        }
    }
}

fn collect_definitions(
    file: &syn::File,
    relative: &str,
) -> (Vec<String>, Vec<ExternalUiSymbolSpan>) {
    let mut visitor = DependencyDefinitionVisitor::default();
    visitor.visit_file(file);
    let found = visitor
        .symbols
        .iter()
        .filter(|symbol| REQUIRED.contains(&symbol.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let mut spans = Vec::new();
    if !found.is_empty() {
        for symbol in &visitor.symbols {
            definition::add_required_span(&visitor, symbol, relative, &mut spans);
        }
    }
    (found, spans)
}
