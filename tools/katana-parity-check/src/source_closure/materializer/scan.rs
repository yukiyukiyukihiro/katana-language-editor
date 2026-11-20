#[cfg(test)]
use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use super::super::{
    actual_reference::ActualReferenceBinding, input_validation::resolve_seed_path,
    operational_input::SourceClosureInput, path_resolution::validate_source_path,
    scan_state::ScanState,
};

#[cfg(test)]
#[path = "scan/sdk_branch_tests.rs"]
mod sdk_branch_tests;
#[cfg(test)]
#[path = "scan/sdk_bytes_tests.rs"]
mod sdk_bytes_tests;

pub(super) fn scan_sources(
    binding: &ActualReferenceBinding<'_>,
    input: &SourceClosureInput,
) -> Result<ScanState, String> {
    let seeds = input
        .katana_seed_paths
        .iter()
        .map(|seed| resolve_seed_path(binding.katana_root(), seed))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(crate::source_closure::source_scan_queue::run(&ProductionAuthority(binding), seeds)?.state)
}

#[cfg(test)]
pub(super) fn source(
    binding: &ActualReferenceBinding<'_>,
    path: PathBuf,
    state: &mut ScanState,
    queue: &mut VecDeque<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    crate::source_closure::source_scan_queue::scan(
        &ProductionAuthority(binding),
        &path,
        state,
        queue,
        seen,
    )?;
    Ok(())
}

struct ProductionAuthority<'a, 'verified>(&'a ActualReferenceBinding<'verified>);

impl crate::source_closure::source_scan_queue::QueueAuthority for ProductionAuthority<'_, '_> {
    fn source_text<'a>(&self, relative: &str, bytes: &'a [u8]) -> Result<&'a str, String> {
        std::str::from_utf8(bytes).map_err(|error| {
            format!(
                "seed source {} is not valid UTF-8: {error}",
                self.0.katana_root().join(relative).display()
            )
        })
    }
    fn parse_error(&self, relative: &str, error: syn::Error) -> String {
        format!(
            "failed to parse seed source {}: {error}",
            self.0.katana_root().join(relative).display()
        )
    }
    fn root(&self) -> &Path {
        self.0.katana_root()
    }
    fn checked(&self, path: &Path) -> Result<PathBuf, String> {
        validate_source_path(self.0.katana_root(), path)
    }
    fn read(&self, relative: &str) -> Result<Vec<u8>, String> {
        self.0.read_source(&self.0.katana_root().join(relative))
    }
    fn verify(&self, relative: &str, sha: &str) -> Result<(), String> {
        self.0.verify_scanned_file(relative, sha)
    }
    fn missing_child(&self, _: &Path, error: String, _: &mut ScanState) -> Result<(), String> {
        Err(format!(
            "resolved source target has invalid path identity: {error}"
        ))
    }
}
