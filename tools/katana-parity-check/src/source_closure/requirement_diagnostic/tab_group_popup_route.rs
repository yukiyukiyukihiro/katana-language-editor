use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use crate::source_closure::structured_leaf_candidates::{
    StructuredLeafCandidate, StructuredLeafCandidatesReport,
};

const REQUIREMENT: &str = "document.tab-operation-family";

mod pins;
use pins::{ACTIONS, SOURCES};

struct PopupPin {
    route: RoutePin,
    handler_path: &'static str,
    group_field: &'static str,
    state_assignment: usize,
    save_call: usize,
}

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct TabGroupPopupDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    actions: Vec<PopupAction>,
}

#[derive(serde::Serialize)]
struct PopupAction {
    action: &'static str,
    source_candidate_fingerprint: String,
    group_field: &'static str,
    handler_path: &'static str,
    state_assignment: usize,
    save_call: usize,
}

pub(in crate::source_closure) fn reviewed_popup_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    super::reviewed_source::verify_available_sources(SOURCES, sources)?;
    ACTIONS
        .iter()
        .map(|pin| pin.route.candidate(report))
        .collect()
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<TabGroupPopupDiagnostic, String> {
    let sources = inspect_sources(SOURCES, |path| read_and_verify(root, path))?;
    let actions = ACTIONS
        .iter()
        .map(|pin| {
            let candidate = pin.route.candidate(candidates)?;
            Ok(PopupAction {
                action: pin.route.action,
                source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
                group_field: pin.group_field,
                handler_path: pin.handler_path,
                state_assignment: pin.state_assignment,
                save_call: pin.save_call,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(TabGroupPopupDiagnostic {
        requirement_id: REQUIREMENT,
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        actions,
    })
}
