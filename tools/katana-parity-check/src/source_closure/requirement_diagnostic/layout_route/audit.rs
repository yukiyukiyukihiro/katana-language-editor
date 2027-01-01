use std::path::Path;

use super::super::checkout::read_and_verify;
use super::{FixedSource, LayoutRouteDiagnostic, MUTATION, REOPEN, RESET, STATE, verify};
use crate::source_closure::{
    fingerprint::sha256_hex, structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<LayoutRouteDiagnostic, String> {
    let paths = [STATE, MUTATION, REOPEN, RESET];
    let bytes = read_fixed_sources(root, &paths)?;
    let texts = bytes
        .iter()
        .map(|b| std::str::from_utf8(b).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let [state, mutation, reopen, reset] = texts.as_slice() else {
        return Err("layout source inventory changed".into());
    };
    let anchors = verify(state, mutation, reopen, reset)?;
    Ok(LayoutRouteDiagnostic {
        requirement_id: "view.layout-persistence",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        fixture_is_disk_persistence_proof: false,
        sources: paths
            .into_iter()
            .zip(bytes)
            .map(|(path, bytes)| FixedSource {
                path,
                sha256: sha256_hex(&bytes),
            })
            .collect(),
        anchors,
        scroll_sync: super::scroll_sync::audit(root, candidates)?,
        view_controls: super::view_controls::audit(root, candidates)?,
    })
}

fn read_fixed_sources(root: &Path, paths: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    paths
        .iter()
        .map(|path| read_and_verify(root, path))
        .collect()
}
