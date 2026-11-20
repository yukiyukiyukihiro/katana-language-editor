use std::collections::BTreeMap;

use super::materialize_branch_catalog_with_reader;
use crate::source_closure::{
    fingerprint::sha256_hex,
    model::{BranchCatalogArtifact, ManifestRoot, ProfileRecord},
    scan_state::ScanState,
};

pub(in crate::source_closure) fn materialize_captured_branch_catalog(
    root: ManifestRoot,
    state: &ScanState,
    sources: &[(&str, &str, &str)],
) -> Result<BranchCatalogArtifact, String> {
    /* WHY: 元producerの空profiles診断を保ち、明示入力だけを別入口で受け取る。 */
    materialize_captured_branch_catalog_with_profiles(root, state, &[], sources)
}

pub(in crate::source_closure) fn materialize_captured_branch_catalog_with_profiles(
    root: ManifestRoot,
    state: &ScanState,
    profiles: &[ProfileRecord],
    sources: &[(&str, &str, &str)],
) -> Result<BranchCatalogArtifact, String> {
    let captured = authenticated_index(state, sources)?;
    materialize_branch_catalog_with_reader(root, state, profiles, |path| {
        let path = path
            .to_str()
            .ok_or("captured branch source path is not UTF-8")?;
        captured
            .get(path)
            .map(|text| (*text).to_owned())
            .ok_or_else(|| format!("captured branch source is missing: {path}"))
    })
}

fn authenticated_index<'a>(
    state: &ScanState,
    sources: &[(&'a str, &str, &'a str)],
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let mut captured = BTreeMap::new();
    for &(path, hash, text) in sources {
        let file = state
            .files
            .get(path)
            .ok_or_else(|| format!("captured branch source is outside scan: {path}"))?;
        if file.sha256 != hash || sha256_hex(text.as_bytes()) != hash {
            return Err(format!("captured branch source SHA mismatch: {path}"));
        }
        if captured.insert(path, text).is_some() {
            return Err(format!("duplicate captured branch source: {path}"));
        }
    }
    if captured.len() != state.files.len() {
        return Err("captured branch source population differs from scan".into());
    }
    Ok(captured)
}

#[cfg(test)]
#[path = "captured_tests.rs"]
mod tests;
