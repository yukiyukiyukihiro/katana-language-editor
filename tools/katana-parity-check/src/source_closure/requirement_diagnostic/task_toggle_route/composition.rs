use super::super::checkout::read_and_verify;
use super::{DISPATCH, HANDLER, RouteSpan, verify};
use crate::source_closure::fingerprint::sha256_hex;

const REQUIREMENT_ID: &str = "preview.task-toggle-stale-or-missing";

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct TaskToggleRouteDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<FixedSource>,
    routes: Vec<RouteSpan>,
}

#[derive(serde::Serialize)]
struct FixedSource {
    path: &'static str,
    sha256: String,
}

pub(in crate::source_closure::requirement_diagnostic) fn audit(
    root: &std::path::Path,
) -> Result<TaskToggleRouteDiagnostic, String> {
    let dispatch = read_and_verify(root, DISPATCH)?;
    let handler = read_and_verify(root, HANDLER)?;
    let dispatch_text = std::str::from_utf8(&dispatch).map_err(|error| error.to_string())?;
    let handler_text = std::str::from_utf8(&handler).map_err(|error| error.to_string())?;
    let routes = verify(dispatch_text, handler_text)?;
    Ok(TaskToggleRouteDiagnostic {
        requirement_id: REQUIREMENT_ID,
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: vec![
            FixedSource {
                path: DISPATCH,
                sha256: sha256_hex(&dispatch),
            },
            FixedSource {
                path: HANDLER,
                sha256: sha256_hex(&handler),
            },
        ],
        routes,
    })
}
