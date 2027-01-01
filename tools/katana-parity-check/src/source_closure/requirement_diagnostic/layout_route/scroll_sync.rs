use std::path::Path;

use super::super::checkout::read_and_verify;
use super::super::reviewed_source::{RoutePin, SourceEvidence, SourcePin, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

const TOOLS_PATH: &str = "crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs";
const DISPATCH_PATH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const CHANGED_BRANCH: (usize, usize) = (61, 63);
const CONSTRUCTION_LINE: usize = 62;
const DISPATCH_LINES: (usize, usize) = (64, 66);

const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: TOOLS_PATH,
        sha256: "sha256:9d9dfca9e620dcfd42d3115a59a58482317f39bf2b6a857f3cf736e391b9539c",
        lines: &[
            (42, "if is_split {"),
            (
                52,
                "let mut sync = self.app.state.scroll.sync_override.unwrap_or(config_sync);",
            ),
            (54, "crate::widgets::LabeledToggle::new("),
            (56, "&mut sync,"),
            (61, "if sync_resp.changed() {"),
            (
                62,
                "self.app.pending_action = AppAction::ToggleScrollSync(sync);",
            ),
        ],
    },
    SourcePin {
        path: "crates/katana-ui/src/widgets/toggle/ui.rs",
        sha256: "sha256:f222974c56307b34631f388017b220968c1eec490f1c288897ebe219a64a14d5",
        lines: &[
            (93, "if response.clicked() {"),
            (94, "*self.on = !*self.on;"),
            (95, "response.mark_changed();"),
        ],
    },
    SourcePin {
        path: DISPATCH_PATH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[
            (64, "AppAction::ToggleScrollSync(is_on) => {"),
            (65, "self.state.scroll.sync_override = Some(is_on);"),
        ],
    },
];

#[derive(serde::Serialize)]
pub(super) struct ScrollSyncRoute {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    outcomes: [Outcome; 2],
    direct_candidates: Vec<DirectCandidate>,
}

#[derive(serde::Serialize)]
struct Outcome {
    requirement_id: &'static str,
    resolved_setting_before_click: bool,
    host_override_after_click: bool,
}

const OUTCOMES: [Outcome; 2] = [
    Outcome {
        requirement_id: "view.scroll-sync.enable",
        resolved_setting_before_click: false,
        host_override_after_click: true,
    },
    Outcome {
        requirement_id: "view.scroll-sync.disable",
        resolved_setting_before_click: true,
        host_override_after_click: false,
    },
];

#[derive(serde::Serialize)]
struct DirectCandidate {
    requirement_id: &'static str,
    source_candidate_fingerprint: String,
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<ScrollSyncRoute, String> {
    let mut route = inspect(|path| read_and_verify(root, path))?;
    for outcome in &route.outcomes {
        route
            .direct_candidates
            .push(select_candidate(candidates, outcome.requirement_id)?);
    }
    Ok(route)
}

fn select_candidate(
    candidates: &StructuredLeafCandidatesReport,
    requirement_id: &'static str,
) -> Result<DirectCandidate, String> {
    let candidate = RoutePin {
        requirement: requirement_id,
        action: "ToggleScrollSync",
        binding_path: TOOLS_PATH,
        branch_lines: CHANGED_BRANCH,
        construction_lines: (CONSTRUCTION_LINE, CONSTRUCTION_LINE),
        dispatch_path: DISPATCH_PATH,
        dispatch_lines: DISPATCH_LINES,
    }
    .candidate(candidates)?;
    Ok(DirectCandidate {
        requirement_id,
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
    })
}

fn inspect(read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<ScrollSyncRoute, String> {
    let sources = inspect_sources(SOURCES, read)?;
    Ok(ScrollSyncRoute {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        direct_candidates: Vec::new(),
        outcomes: OUTCOMES,
    })
}

#[cfg(test)]
#[path = "scroll_sync_tests.rs"]
mod tests;
