use std::path::Path;

use super::super::checkout::read_and_verify;
use crate::source_closure::{
    fingerprint::sha256_hex, structured_leaf_candidates::StructuredLeafCandidatesReport,
};

const TOOLS_PATH: &str = "crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs";
const DISPATCH_PATH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const CHANGED_BRANCH: (usize, usize) = (61, 63);
const CONSTRUCTION_LINE: usize = 62;
const DISPATCH_LINES: (usize, usize) = (64, 66);

struct SourcePin {
    path: &'static str,
    sha256: &'static str,
    lines: &'static [(usize, &'static str)],
}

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
struct SourceEvidence {
    path: &'static str,
    sha256: &'static str,
    lines: Vec<usize>,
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
    let mut matching = candidates.candidates.iter().filter(|candidate| {
        let binding = &candidate.requirement_binding;
        let route = &candidate.route;
        binding.requirement_id == requirement_id
            && binding.source_path == TOOLS_PATH
            && (binding.span_start_line, binding.span_end_line) == CHANGED_BRANCH
            && route.action_variant == "ToggleScrollSync"
            && route.construction.matches_line_range(
                TOOLS_PATH,
                CONSTRUCTION_LINE,
                CONSTRUCTION_LINE,
            )
            && route
                .dispatch
                .matches_line_range(DISPATCH_PATH, DISPATCH_LINES.0, DISPATCH_LINES.1)
    });
    let candidate = matching
        .next()
        .ok_or_else(|| format!("missing reviewed source candidate: {requirement_id}"))?;
    if matching.next().is_some() {
        return Err(format!(
            "multiple reviewed source candidates: {requirement_id}"
        ));
    }
    Ok(DirectCandidate {
        requirement_id,
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
    })
}

fn inspect(read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<ScrollSyncRoute, String> {
    let sources = SOURCES
        .iter()
        .map(|pin| {
            let bytes = read(pin.path)?;
            verify_source(pin, &bytes)?;
            Ok(SourceEvidence {
                path: pin.path,
                sha256: pin.sha256,
                lines: pin.lines.iter().map(|(line, _)| *line).collect(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(ScrollSyncRoute {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        direct_candidates: Vec::new(),
        outcomes: OUTCOMES,
    })
}

fn verify_source(pin: &SourcePin, bytes: &[u8]) -> Result<(), String> {
    let source = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    if sha256_hex(bytes) != pin.sha256
        || pin
            .lines
            .iter()
            .any(|(line, expected)| source.lines().nth(line - 1).map(str::trim) != Some(expected))
    {
        return Err(format!(
            "reviewed scroll synchronization source differs: {}",
            pin.path
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "scroll_sync_tests.rs"]
mod tests;
