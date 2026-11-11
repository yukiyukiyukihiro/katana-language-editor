use std::path::Path;

use super::{HISTORY, Source, UI, WORKSPACE, WorkspaceSearchRouteDiagnostic, verify};
use crate::source_closure::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};

pub(in crate::source_closure::requirement_diagnostic) fn audit(
    root: &Path,
) -> Result<WorkspaceSearchRouteDiagnostic, String> {
    let paths = [UI, HISTORY, WORKSPACE];
    let sdk = SdkSourceRoot::open(root)?;
    let bytes = paths
        .iter()
        .map(|path| sdk.read(path))
        .collect::<Result<Vec<_>, _>>()?;
    let texts = bytes
        .iter()
        .map(|b| std::str::from_utf8(b).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let [ui, _, workspace] = texts.as_slice() else {
        return Err("workspace search source inventory changed".into());
    };
    let anchors = verify(ui, workspace)?;
    Ok(WorkspaceSearchRouteDiagnostic {
        requirement_id: "workspace-search.markdown-history-family",
        passing_claimed: false,
        sources: paths
            .into_iter()
            .zip(bytes)
            .map(|(path, bytes)| Source {
                path,
                sha256: sha256_hex(&bytes),
            })
            .collect(),
        anchors,
    })
}
