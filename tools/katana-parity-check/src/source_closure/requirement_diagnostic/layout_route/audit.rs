use std::path::Path;

use super::super::checkout::read_and_verify;
use super::{FixedSource, LayoutRouteDiagnostic, MUTATION, REOPEN, RESET, STATE, verify};
use crate::source_closure::fingerprint::sha256_hex;

pub(super) fn audit(root: &Path) -> Result<LayoutRouteDiagnostic, String> {
    let paths = [STATE, MUTATION, REOPEN, RESET];
    let mut bytes = Vec::new();
    for path in paths {
        bytes.push(read_and_verify(root, path)?);
    }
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
    })
}
