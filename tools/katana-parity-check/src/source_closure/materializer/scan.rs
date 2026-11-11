use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use syn::parse_file;

use super::super::actual_reference::ActualReferenceBinding;
use super::super::ast_scan::SourceClosureVisitor;
use super::super::fingerprint::sha256_hex;
use super::super::input_validation::resolve_seed_path;
use super::super::operational_input::SourceClosureInput;
use super::super::path_resolution::{relative_path, validate_source_path};
use super::super::scan_state::ScanState;

#[cfg(test)]
#[path = "scan/sdk_bytes_tests.rs"]
mod sdk_bytes_tests;

#[cfg(test)]
#[path = "scan/sdk_branch_tests.rs"]
mod sdk_branch_tests;

pub(super) fn scan_sources(
    binding: &ActualReferenceBinding<'_>,
    input: &SourceClosureInput,
) -> Result<ScanState, String> {
    let mut state = ScanState::default();
    let mut discovered = input
        .katana_seed_paths
        .iter()
        .map(|seed| resolve_seed_path(binding.katana_root(), seed))
        .collect::<Result<VecDeque<_>, _>>()?;
    let mut seen = BTreeSet::new();

    while let Some(source_path) = discovered.pop_front() {
        source(binding, source_path, &mut state, &mut discovered, &mut seen)?;
    }
    state.finalize_unscanned_targets();
    super::super::qualified_action_binding::resolve(&mut state, |path| {
        binding.read_source(&binding.katana_root().join(path))
    })?;
    for (path, file) in &state.files {
        binding.verify_scanned_file(path, &file.sha256)?;
    }
    Ok(state)
}

pub(super) fn source(
    binding: &ActualReferenceBinding<'_>,
    source_path: PathBuf,
    state: &mut ScanState,
    discovered: &mut VecDeque<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    let source_path = validate_source_path(binding.katana_root(), &source_path)?;
    if !seen.insert(source_path.clone()) {
        return Ok(());
    }
    let source_bytes = binding.read_source(&source_path)?;
    let source_hash = sha256_hex(&source_bytes);
    let file = parse_source(&source_path, &source_bytes)?;
    let current_relative_path = relative_path(binding.katana_root(), &source_path);
    binding.verify_scanned_file(&current_relative_path, &source_hash)?;
    state.record_file(current_relative_path.clone(), source_hash);
    let mut discovered_children = Vec::new();
    SourceClosureVisitor::new(
        binding.katana_root(),
        &source_path,
        &current_relative_path,
        state,
        &mut discovered_children,
    )
    .scan_file(&file);
    for child in discovered_children {
        let child_path = validate_source_path(binding.katana_root(), &child).map_err(|error| {
            format!("resolved source target has invalid path identity: {error}")
        })?;
        discovered.push_back(child_path);
    }
    Ok(())
}

fn parse_source(source_path: &Path, source_bytes: &[u8]) -> Result<syn::File, String> {
    let source = std::str::from_utf8(source_bytes).map_err(|error| {
        format!(
            "seed source {} is not valid UTF-8: {error}",
            source_path.display()
        )
    })?;
    parse_file(source).map_err(|error| {
        format!(
            "failed to parse seed source {}: {error}",
            source_path.display()
        )
    })
}
