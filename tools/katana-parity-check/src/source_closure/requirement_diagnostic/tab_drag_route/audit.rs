use super::super::checkout::read_and_verify;
use super::{CALLER, FixedSource, ROUTE, TabDragRouteDiagnostic, WRAPPER, verify};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure::requirement_diagnostic) fn audit(
    root: &std::path::Path,
) -> Result<TabDragRouteDiagnostic, String> {
    let caller = read_and_verify(root, CALLER)?;
    let wrapper = read_and_verify(root, WRAPPER)?;
    let route = read_and_verify(root, ROUTE)?;
    let caller_text = std::str::from_utf8(&caller).map_err(|error| error.to_string())?;
    let wrapper_text = std::str::from_utf8(&wrapper).map_err(|error| error.to_string())?;
    let route_text = std::str::from_utf8(&route).map_err(|error| error.to_string())?;
    let routes = verify(caller_text, wrapper_text, route_text)?;
    Ok(TabDragRouteDiagnostic {
        requirement_id: "document.tab-operation-family",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: vec![
            FixedSource {
                path: CALLER,
                sha256: sha256_hex(&caller),
            },
            FixedSource {
                path: WRAPPER,
                sha256: sha256_hex(&wrapper),
            },
            FixedSource {
                path: ROUTE,
                sha256: sha256_hex(&route),
            },
        ],
        routes,
    })
}
