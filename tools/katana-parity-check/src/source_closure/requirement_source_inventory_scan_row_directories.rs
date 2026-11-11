use std::collections::BTreeSet;

use super::super::super::artifact_model::SourceClosureArtifact;
use super::{Entries, References};

pub(super) fn add_directory_references(
    id: &str,
    cell: &str,
    source: &SourceClosureArtifact,
    references: &mut References,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) {
    for directory in super::super::super::source_requirements_ledger::SourceRequirementsLedger::normalized_directory_prefixes(cell) {
        let prefix = format!("{directory}/");
        let paths = source
            .files
            .iter()
            .filter(|file| file.path.starts_with(&prefix))
            .map(|file| file.path.clone())
            .collect::<BTreeSet<_>>();
        if paths.is_empty() {
            unresolved.insert(format!("unexpanded directory: {directory}/**"));
        }
        for path in paths {
            add_directory_reference(id, &directory, path, source, references, unresolved, entries);
        }
    }
}

fn add_directory_reference(
    id: &str,
    directory: &str,
    path: String,
    source: &SourceClosureArtifact,
    references: &mut References,
    unresolved: &mut BTreeSet<String>,
    entries: &mut Entries,
) {
    let raw = format!("{directory}/**");
    let count = source.files.iter().filter(|file| file.path == path).count();
    let status = if count == 1 {
        super::super::add(entries, id, &path, &raw);
        "resolved"
    } else {
        unresolved.insert(format!("duplicate scanned source: {path}"));
        "duplicate_scanned"
    };
    references.insert(
        (raw.clone(), Some(path.clone())),
        super::source_reference(&raw, path, status),
    );
}
