use std::path::{Path, PathBuf};

mod invocation;
mod lock;
mod output;
mod source;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod archive_layout_tests;

use super::actual_reference::ActualReferenceBinding;
use super::edge_model::{ExternalUiDependency, ExternalUiInvocationEdge};
use super::source_anchor::typed_context::TypedAnchor;
pub(super) use invocation::qualified_call_anchors;
use invocation::{katana_edges, scan_katana_sources};
use lock::{LockPackage, parse_lock, resolve_package_archive, resolve_package_root};
use output::finish;
use source::{captured_dependency_sources, dependency_sources};
use std::collections::BTreeMap;

#[cfg(test)]
use invocation::read_katana_sources;
#[cfg(test)]
use source::DependencyDefinitionVisitor;

pub(super) const PACKAGE: &str = "egui";
pub(super) const ARCHIVE_EVIDENCE_PATH: &str = "provenance/external-ui/egui.crate";

pub(super) fn is_archive_evidence_path(path: &str) -> bool {
    path.strip_prefix("evidence/").unwrap_or(path) == ARCHIVE_EVIDENCE_PATH
}
pub(super) const REQUIRED: [&str; 6] = [
    "TextEdit::multiline",
    "TextEdit::load_state",
    "TextEdit::store_state",
    "TextEdit::show",
    "Event::Paste",
    "InputState::consume_shortcut",
];

pub(super) fn capture_locked_archive(katana_root: &Path, lock: &[u8]) -> Result<Vec<u8>, String> {
    let mut unresolved = Vec::new();
    let (package, locations) = resolve_locked_source(katana_root, lock, &mut unresolved);
    match locations {
        Some(locations) if unresolved.is_empty() => {
            source::read_verified_bytes(&locations.archive, &package)
        }
        _ => Err(format!(
            "cannot capture fixed egui archive: {}",
            unresolved.join("; ")
        )),
    }
}

pub(super) fn verify_archive_evidence_digest(lock: &[u8], digest: &str) -> Result<(), String> {
    let mut unresolved = Vec::new();
    let package = parse_lock(lock, &mut unresolved);
    if !unresolved.is_empty() {
        return Err(format!(
            "cannot authenticate captured egui archive: {}",
            unresolved.join("; ")
        ));
    }
    let package = package.ok_or("missing egui package in fixed Cargo.lock")?;
    if digest.strip_prefix("sha256:") != Some(package.checksum.as_str()) {
        return Err("captured egui archive differs from fixed Cargo.lock checksum".into());
    }
    Ok(())
}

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

pub(super) struct ExternalDefinition {
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) anchor: TypedAnchor,
}

pub(super) fn captured_definitions(
    lock: &[u8],
    archive: &[u8],
) -> Result<BTreeMap<String, ExternalDefinition>, String> {
    source::collect(archive, &authenticated_package(lock)?)
}

fn authenticated_package(lock: &[u8]) -> Result<LockPackage, String> {
    let mut errors = Vec::new();
    parse_lock(lock, &mut errors)
        .filter(|_| errors.is_empty())
        .ok_or_else(|| errors.join("; "))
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
    let Some(package) = parse_lock(lock, unresolved) else {
        return (LockPackage::default(), None);
    };
    let locations = resolve_package_root(root, &package, unresolved).and_then(|root| {
        let archive = resolve_package_archive(&root, &package, unresolved)?;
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
