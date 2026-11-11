use std::collections::{BTreeMap, BTreeSet};

use super::super::artifact_model::SourceClosureArtifact;
use super::super::requirement_source_inventory::RequirementSourceReference;
use super::super::source_requirement_alias_ledger::AliasEntry;
use super::super::source_requirements_ledger::SourceRequirementsLedger;
use super::{Facts, RowSources};

#[path = "requirement_source_inventory_scan_row_directories.rs"]
mod directories;

pub(in crate::source_closure) fn row(
    id: &str,
    cell: &str,
    source: &SourceClosureArtifact,
    aliases: Option<&Vec<&AliasEntry>>,
) -> RowSources {
    let mut references = BTreeMap::new();
    let mut unresolved = BTreeSet::new();
    let mut entries = BTreeMap::new();
    add_documented_references(
        id,
        cell,
        source,
        &mut references,
        &mut unresolved,
        &mut entries,
    );
    add_alias_references(
        id,
        aliases,
        source,
        &mut references,
        &mut unresolved,
        &mut entries,
    );
    add_cell_unresolved(cell, &references, &mut unresolved);
    RowSources {
        references: references.into_values().collect(),
        unresolved,
        entries,
    }
}

pub(super) type References = BTreeMap<(String, Option<String>), RequirementSourceReference>;
pub(super) type Entries = BTreeMap<(String, String), Facts>;

fn add_documented_references(
    id: &str,
    cell: &str,
    source: &SourceClosureArtifact,
    references: &mut References,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) {
    add_source_references(id, cell, source, references, unresolved, entries);
    directories::add_directory_references(id, cell, source, references, unresolved, entries);
}

fn add_source_references(
    id: &str,
    cell: &str,
    source: &SourceClosureArtifact,
    references: &mut References,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) {
    for token in SourceRequirementsLedger::source_tokens(cell) {
        for path in SourceRequirementsLedger::normalized_source_paths(&token) {
            let count = source.files.iter().filter(|file| file.path == path).count();
            let status = source_status(id, &path, &token, count, unresolved, entries);
            references.insert(
                (token.clone(), Some(path.clone())),
                source_reference(&token, path, status),
            );
        }
    }
}

fn source_status(
    id: &str,
    path: &str,
    provenance: &str,
    count: usize,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) -> &'static str {
    match count {
        0 => {
            unresolved.insert(format!("unscanned source: {path}"));
            "unscanned"
        }
        1 => {
            super::add(entries, id, path, provenance);
            "resolved"
        }
        _ => {
            unresolved.insert(format!("duplicate scanned source: {path}"));
            "duplicate_scanned"
        }
    }
}

fn add_alias_references(
    id: &str,
    aliases: Option<&Vec<&AliasEntry>>,
    source: &SourceClosureArtifact,
    references: &mut References,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) {
    for alias in aliases.into_iter().flatten() {
        let count = source
            .files
            .iter()
            .filter(|file| file.path == alias.source_path)
            .count();
        if count != 1 {
            unresolved.insert(format!("alias source unavailable: {}", alias.source_path));
        }
        if count == 1 {
            super::add(entries, id, &alias.source_path, &alias.short_reference);
        }
        references.insert(
            (
                alias.short_reference.clone(),
                Some(alias.source_path.clone()),
            ),
            source_reference(
                &alias.short_reference,
                alias.source_path.clone(),
                if count == 1 { "resolved" } else { "unresolved" },
            ),
        );
    }
}

fn add_cell_unresolved(cell: &str, references: &References, unresolved: &mut BTreeSet<String>) {
    for token in SourceRequirementsLedger::source_tokens(cell) {
        if SourceRequirementsLedger::normalized_source_paths(&token).is_empty()
            && !references
                .keys()
                .any(|(raw_reference, _)| raw_reference == &token)
        {
            unresolved.insert(format!("unknown source reference: {token}"));
        }
    }
    if cell.contains("::") {
        unresolved.insert(format!("unclassified semantic reference: {cell}"));
    }
    if references.is_empty() && unresolved.is_empty() {
        unresolved.insert(if cell.trim().is_empty() {
            "source reference is missing".into()
        } else {
            format!("unknown source reference: {cell}")
        });
    }
}

fn source_reference(raw: &str, path: String, status: &str) -> RequirementSourceReference {
    RequirementSourceReference {
        raw_reference: raw.to_string(),
        normalized_path: Some(path),
        status: status.to_string(),
    }
}
