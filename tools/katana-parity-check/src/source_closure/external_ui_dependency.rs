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
use invocation::{katana_edges, scan_katana_sources};
use lock::{LockPackage, parse_lock, resolve_package_archive, resolve_package_root};
use output::finish;
use source::dependency_sources;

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
