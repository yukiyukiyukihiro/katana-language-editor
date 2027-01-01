use std::path::Path;

use super::{Fixture, authority};
use crate::source_closure::scan_state::ScanState;

#[path = "build/artifacts.rs"]
mod artifacts;
#[path = "build/scan.rs"]
pub(super) mod scan;

pub(in crate::source_closure::branch_catalog::scope_evidence) fn from_sources(
    root_path: &Path,
    files: &[(&str, &str)],
) -> Result<(Fixture, ScanState), String> {
    let root = authority::synthetic_root();
    let (state, sources) = scan::scan_fixture_sources(root_path, files)?;
    let profiles = authority::profiles(&state.edges)?;
    let (records, captured) = scan::fixture_branches(&state, &profiles, &sources)?;
    artifacts::assemble_fixture(root, profiles, sources, records, captured, state)
}
