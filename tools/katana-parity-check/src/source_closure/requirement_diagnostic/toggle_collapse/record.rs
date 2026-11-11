use serde::Serialize;

#[derive(Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct ToggleCollapseDiagnostic {
    pub(super) diagnostic_only: bool,
    pub(super) execution_performed: bool,
    pub(super) passing_claimed: bool,
    pub(super) sources: Vec<FixedSource>,
    pub(in crate::source_closure::requirement_diagnostic) routes: Vec<RouteSpan>,
}

#[derive(Serialize)]
pub(super) struct FixedSource {
    pub(super) path: &'static str,
    pub(super) sha256: String,
}

#[derive(Serialize)]
pub(in crate::source_closure) struct RouteSpan {
    pub(in crate::source_closure::requirement_diagnostic) distinction: &'static str,
    pub(in crate::source_closure::requirement_diagnostic) path: &'static str,
    pub(in crate::source_closure::requirement_diagnostic) start_line: usize,
    pub(super) start_column: usize,
    pub(in crate::source_closure::requirement_diagnostic) end_line: usize,
    pub(super) end_column: usize,
}
