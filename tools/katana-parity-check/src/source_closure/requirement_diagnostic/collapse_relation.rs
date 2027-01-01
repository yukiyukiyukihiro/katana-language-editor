use serde::Serialize;

use crate::source_closure::{
    artifact_model::BranchCatalogArtifact,
    requirement_diagnostic::toggle_collapse::ToggleCollapseDiagnostic,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) const HEADER_PATH: &str = "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs";
pub(super) const DISPATCH_PATH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
pub(super) const HANDLER_PATH: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";
const DISPATCH_START: usize = 109;
const DISPATCH_END: usize = 111;
const GUARD_START: usize = 66;
const GUARD_END: usize = 68;
const CONTINUATION_START: usize = 72;
const CONTINUATION_END: usize = 88;

mod selectors;
use selectors::{select_action_candidate, select_branches};

#[derive(Debug, Serialize)]
pub(in crate::source_closure) struct CollapseRelationDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    action_candidate: String,
    collapsed_branch_id: String,
    active_outside_branch_id: String,
    missing_active_document_branch_id: String,
    continuation: RouteEvidence,
}

#[derive(Debug, Serialize)]
struct RouteEvidence {
    distinction: &'static str,
    path: &'static str,
    start_line: usize,
    end_line: usize,
}

impl CollapseRelationDiagnostic {
    pub(in crate::source_closure) fn matches_candidate(&self, fingerprint: &str) -> bool {
        self.action_candidate == fingerprint
    }
}

pub(in crate::source_closure) fn build_from_sdk(
    candidates: &StructuredLeafCandidatesReport,
    catalog: &BranchCatalogArtifact,
) -> Result<CollapseRelationDiagnostic, String> {
    let sdk = crate::source_closure::fixed_reference::SdkSourceRoot::open_default()?;
    let toggle = super::toggle_collapse::audit_sdk(&sdk)?;
    build(candidates, catalog, &toggle)
}

pub(in crate::source_closure) fn build_from_captured(
    candidates: &StructuredLeafCandidatesReport,
    catalog: &BranchCatalogArtifact,
    dispatch: &str,
    handler: &str,
) -> Result<CollapseRelationDiagnostic, String> {
    let toggle = super::toggle_collapse::build_record(dispatch.as_bytes(), handler.as_bytes())?;
    build(candidates, catalog, &toggle)
}

pub(super) fn build(
    candidates: &StructuredLeafCandidatesReport,
    catalog: &BranchCatalogArtifact,
    toggle: &ToggleCollapseDiagnostic,
) -> Result<CollapseRelationDiagnostic, String> {
    let candidate = select_action_candidate(candidates)?;
    selectors::require_header_branch(&catalog.branches, candidate)?;
    let continuation = validate_routes(toggle, candidate)?;

    let branches = select_branches(&catalog.branches)?;

    Ok(CollapseRelationDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        action_candidate: candidate.identity_fingerprint.clone(),
        collapsed_branch_id: branches.collapsed.branch_id.clone(),
        active_outside_branch_id: branches.active_outside.branch_id.clone(),
        missing_active_document_branch_id: branches.missing_active_document.branch_id.clone(),
        continuation: RouteEvidence {
            distinction: continuation.distinction,
            path: HANDLER_PATH,
            start_line: continuation.start_line,
            end_line: continuation.end_line,
        },
    })
}

fn unique_route(
    diagnostic: &ToggleCollapseDiagnostic,
    distinction: &'static str,
) -> Result<RouteEvidence, String> {
    let matches = diagnostic
        .routes
        .iter()
        .filter(|route| route.distinction == distinction)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [route] => Ok(RouteEvidence {
            distinction: route.distinction,
            path: route.path,
            start_line: route.start_line,
            end_line: route.end_line,
        }),
        _ => Err(format!(
            "expected one {distinction} diagnostic route, found {}",
            matches.len()
        )),
    }
}

fn require_route(
    diagnostic: &ToggleCollapseDiagnostic,
    distinction: &'static str,
    path: &'static str,
    start: usize,
    end: usize,
) -> Result<(), String> {
    let route = unique_route(diagnostic, distinction)?;
    if route.path != path || route.start_line != start || route.end_line != end {
        return Err(format!("{distinction} diagnostic route changed"));
    }
    Ok(())
}

fn validate_routes(
    toggle: &ToggleCollapseDiagnostic,
    candidate: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate,
) -> Result<RouteEvidence, String> {
    if !candidate.route.dispatch_variant_pattern.matches_line_range(
        DISPATCH_PATH,
        DISPATCH_START,
        DISPATCH_START,
    ) {
        return Err("tab-collapse dispatch variant pattern changed".into());
    }
    require_route(
        toggle,
        "action_dispatch",
        DISPATCH_PATH,
        DISPATCH_START,
        DISPATCH_END,
    )?;
    require_route(
        toggle,
        "collapsed_guard",
        HANDLER_PATH,
        GUARD_START,
        GUARD_END,
    )?;
    validate_continuation(toggle)
}

fn validate_continuation(toggle: &ToggleCollapseDiagnostic) -> Result<RouteEvidence, String> {
    let continuation = unique_route(toggle, "active_document_continuation")?;
    if continuation.path != HANDLER_PATH
        || continuation.start_line != CONTINUATION_START
        || continuation.end_line != CONTINUATION_END
    {
        return Err("active-document continuation route changed".into());
    }
    Ok(continuation)
}
