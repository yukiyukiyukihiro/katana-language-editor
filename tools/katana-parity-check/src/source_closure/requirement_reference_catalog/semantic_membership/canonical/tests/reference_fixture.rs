#![cfg(test)]

use super::*;
use crate::source_closure::{
    edge_model::SourceClosureFile,
    fingerprint::sha256_hex,
    source_scan_queue::{self, QueueAuthority},
};
use std::path::{Path, PathBuf};

pub(super) fn sdk_fixture(extra_paths: &[&str]) -> Result<sdk_fixture::Fixture, String> {
    let mut paths = extra_paths.to_vec();
    for path in super::super::role_contract::reviewed_source_paths() {
        paths.push(path);
    }
    for path in crate::source_closure::requirement_binding::reference_roles::source_paths() {
        paths.push(path);
    }
    sdk_fixture::Fixture::load_with_paths(&paths)
}

pub(super) fn scan(sdk: &SdkSourceRoot, root: &Path) -> Result<ScanState, String> {
    let seeds = crate::source_closure::requirement_diagnostic::reference_seed_paths(root)?;
    Ok(source_scan_queue::run(
        &SdkAuthority { sdk, root },
        seeds.iter().map(|path| root.join(path)).collect(),
    )?
    .state)
}

pub(super) fn files(state: &ScanState) -> Vec<SourceClosureFile> {
    let edges = state
        .edges
        .iter()
        .map(|edge| (edge.id.as_str(), edge))
        .collect::<std::collections::BTreeMap<_, _>>();
    state
        .files
        .iter()
        .map(|(path, file)| SourceClosureFile {
            path: path.clone(),
            sha256: file.sha256.clone(),
            incoming_edges: file
                .incoming_edges
                .iter()
                .filter_map(|id| edges.get(id.as_str()).map(|edge| (**edge).clone()))
                .collect(),
            classification: file.classification.clone(),
            classification_rationale: file.classification_rationale.clone(),
        })
        .collect()
}

struct SdkAuthority<'a> {
    sdk: &'a SdkSourceRoot,
    root: &'a Path,
}

impl QueueAuthority for SdkAuthority<'_> {
    fn root(&self) -> &Path {
        self.root
    }
    fn checked(&self, path: &Path) -> Result<PathBuf, String> {
        crate::source_closure::path_resolution::validate_source_path(self.root, path)
    }
    fn read(&self, relative: &str) -> Result<Vec<u8>, String> {
        self.sdk.read(relative)
    }
    fn verify(&self, relative: &str, sha: &str) -> Result<(), String> {
        if sha256_hex(&self.sdk.read(relative)?) != sha {
            return Err(format!("provided SDK source differs: {relative}"));
        }
        Ok(())
    }
    fn missing_child(
        &self,
        path: &Path,
        error: String,
        state: &mut ScanState,
    ) -> Result<(), String> {
        let path = crate::source_closure::path_resolution::relative_path(self.root, path);
        state.mark_target_unresolved(&path, &std::io::Error::other(error));
        Ok(())
    }
}
