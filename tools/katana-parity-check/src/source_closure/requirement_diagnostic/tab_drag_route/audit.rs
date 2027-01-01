use super::super::checkout::read_and_verify;
use super::{CALLER, DRAG, FixedSource, ROUTE, TabDragRouteDiagnostic, WRAPPER, no_action, verify};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure::requirement_diagnostic) fn audit(
    root: &std::path::Path,
) -> Result<TabDragRouteDiagnostic, String> {
    let caller = read_and_verify(root, CALLER)?;
    let wrapper = read_and_verify(root, WRAPPER)?;
    let route = read_and_verify(root, ROUTE)?;
    let drag = read_and_verify(root, DRAG)?;
    let mut routes = verify(
        source_text(&caller)?,
        source_text(&wrapper)?,
        source_text(&route)?,
    )?;
    routes.extend(no_action::verify(source_text(&drag)?)?);
    Ok(TabDragRouteDiagnostic {
        requirement_id: "document.tab-operation-family",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: [
            (CALLER, caller),
            (WRAPPER, wrapper),
            (ROUTE, route),
            (DRAG, drag),
        ]
        .into_iter()
        .map(|(path, bytes)| FixedSource {
            path,
            sha256: sha256_hex(&bytes),
        })
        .collect(),
        routes,
    })
}

fn source_text(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|error| error.to_string())
}
