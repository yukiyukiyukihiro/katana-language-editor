use std::path::{Path, PathBuf};

mod archive_evidence;
mod invocation;
mod lock;
mod output;
mod registry_facts;
mod source;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod archive_layout_tests;

use super::actual_reference::ActualReferenceBinding;
use super::edge_model::{ExternalUiDependency, ExternalUiInvocationEdge};
#[cfg(test)]
use archive_evidence::verify_epaint_archive_evidence_digest;
pub(super) use archive_evidence::{
    ARCHIVE_EVIDENCE_PATH, EPAINT_ARCHIVE_EVIDENCE_PATH, EPAINT_CURSOR_EVIDENCE_PATH,
    capture_epaint_cursor_proof, capture_locked_archive, capture_locked_epaint_archive,
    is_archive_evidence_path, verified_epaint_cursor_spans, verify_archive_evidence_digest,
};
pub(super) use invocation::qualified_call_anchors;
use invocation::{katana_edges, scan_katana_sources};
#[cfg(test)]
use lock::resolve_package_archive;
use lock::{
    LockPackage, parse_named_lock, resolve_named_package_archive, resolve_named_package_root,
};
use output::finish;
use registry_facts::authenticated_package;
pub(super) use registry_facts::{
    RegistrySyntaxFact, captured_cursor_entry, captured_definitions, captured_editor_input_entries,
    captured_tab_filter_construction,
};
pub(super) use source::{
    CursorSourceSpan, EditorInputRegistryProof, FIXED_EGUI_ARCHIVE_SHA256, FIXED_EGUI_LOCK_SHA256,
    RegistryInputSourceProof, reviewed_cursor_source,
};
use source::{captured_dependency_sources, dependency_sources};

#[cfg(test)]
use invocation::read_katana_sources;
#[cfg(test)]
use source::DependencyDefinitionVisitor;

pub(super) const PACKAGE: &str = "egui";
pub(super) const REQUIRED: [&str; 6] = [
    "TextEdit::multiline",
    "TextEdit::load_state",
    "TextEdit::store_state",
    "TextEdit::show",
    "Event::Paste",
    "InputState::consume_shortcut",
];

pub(super) fn materialize(
    binding: &ActualReferenceBinding<'_>,
) -> Result<ExternalUiDependency, String> {
    let mut unresolved = Vec::new();
    let lock = binding.read_external_ui_lock()?;
    if let Some(archive) = binding.captured_external_ui_archive() {
        return materialize_captured(binding, &lock, archive);
    }
    let (lock_package, locations) =
        resolve_locked_source(binding.katana_root(), &lock, &mut unresolved);
    let Some(locations) = locations else {
        return Ok(unresolved_dependency(lock_package, Vec::new(), unresolved));
    };
    let (source_files, source_symbols, symbol_spans, direct_semantic_edges, source_unresolved) =
        dependency_sources(&locations.root, &locations.archive, &lock_package);
    unresolved.extend(source_unresolved);
    let (edges, edge_unresolved) = katana_edges(binding)?;
    unresolved.extend(edge_unresolved);
    Ok(finish(
        lock_package,
        source_files,
        source_symbols,
        symbol_spans,
        direct_semantic_edges,
        edges,
        unresolved,
    ))
}

fn materialize_captured(
    binding: &ActualReferenceBinding<'_>,
    lock: &[u8],
    archive: &[u8],
) -> Result<ExternalUiDependency, String> {
    let package = authenticated_package(lock)?;
    let (files, symbols, spans, direct_edges, mut unresolved) =
        captured_dependency_sources(archive, &package)?;
    let (edges, edge_unresolved) = katana_edges(binding)?;
    unresolved.extend(edge_unresolved);
    Ok(finish(
        package,
        files,
        symbols,
        spans,
        direct_edges,
        edges,
        unresolved,
    ))
}

pub(super) fn audit_locked_sources(
    reference_root: &Path,
    fixed_lock_bytes: &[u8],
    sources: &[(String, String)],
) -> ExternalUiDependency {
    let (edges, mut unresolved) = scan_katana_sources(sources);
    unresolved.push("diagnostic does not capture transitive semantic closure".into());
    let (lock_package, locations) =
        resolve_locked_source(reference_root, fixed_lock_bytes, &mut unresolved);
    let Some(locations) = locations else {
        return unresolved_dependency(lock_package, edges, unresolved);
    };
    let (files, symbols, spans, direct_semantic_edges, source_unresolved) =
        dependency_sources(&locations.root, &locations.archive, &lock_package);
    unresolved.extend(source_unresolved);
    finish(
        lock_package,
        files,
        symbols,
        spans,
        direct_semantic_edges,
        edges,
        unresolved,
    )
}

struct PackageSourceLocations {
    root: PathBuf,
    archive: PathBuf,
}

fn resolve_locked_source(
    root: &Path,
    lock: &[u8],
    unresolved: &mut Vec<String>,
) -> (LockPackage, Option<PackageSourceLocations>) {
    resolve_named_locked_source(root, lock, PACKAGE, unresolved)
}

fn resolve_named_locked_source(
    root: &Path,
    lock: &[u8],
    name: &str,
    unresolved: &mut Vec<String>,
) -> (LockPackage, Option<PackageSourceLocations>) {
    let Some(package) = parse_named_lock(lock, name, unresolved) else {
        return (LockPackage::default(), None);
    };
    let locations = resolve_named_package_root(root, name, &package, unresolved).and_then(|root| {
        let archive = resolve_named_package_archive(&root, name, &package, unresolved)?;
        Some(PackageSourceLocations { root, archive })
    });
    (package, locations)
}

fn unresolved_dependency(
    package: LockPackage,
    edges: Vec<ExternalUiInvocationEdge>,
    unresolved: Vec<String>,
) -> ExternalUiDependency {
    finish(
        package,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        edges,
        unresolved,
    )
}
