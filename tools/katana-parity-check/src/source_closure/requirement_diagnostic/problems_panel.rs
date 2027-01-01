use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use crate::source_closure::model::BranchCatalogArtifact;
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod effects;
mod pins;
mod scope_branches;
mod status;
use pins::{DIAGNOSTICS, DISPATCH, FRAME, PANEL, RENDERER, SCOPE, STATE, STATUS};

#[derive(serde::Serialize)]
pub(super) struct ProblemsPanelDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    requirements: &'static [RequirementSources],
    toggle_candidate_fingerprint: String,
    direct_scope_branches: scope_branches::ScopeBranches,
    diagnostic_effects: effects::DiagnosticEffects,
    status_bar: status::StatusBarDiagnostic,
}

#[derive(serde::Serialize)]
struct RequirementSources {
    requirement_id: &'static str,
    spans: &'static [SourceSpan],
}

#[derive(serde::Serialize)]
struct SourceSpan {
    path: &'static str,
    start: usize,
    end: usize,
}

pub(super) fn audit(
    root: &Path,
    branches: &BranchCatalogArtifact,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<ProblemsPanelDiagnostic, String> {
    let sources = inspect_sources(pins::SOURCES, |path| read_and_verify(root, path))?;
    let toggle = TOGGLE.candidate(candidates)?;
    Ok(ProblemsPanelDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        requirements: REQUIREMENTS,
        toggle_candidate_fingerprint: toggle.identity_fingerprint.clone(),
        direct_scope_branches: scope_branches::capture(&branches.branches)?,
        diagnostic_effects: effects::audit(root, candidates)?,
        status_bar: status::audit(root)?,
    })
}

const TOGGLE: RoutePin = RoutePin {
    requirement: "diagnostic.problems-panel-toggle",
    action: "ToggleProblemsPanel",
    binding_path: STATUS,
    branch_lines: (89, 91),
    construction_lines: (90, 90),
    dispatch_path: DISPATCH,
    dispatch_lines: (105, 105),
};

/* WHY: 表示スコープの更新と可視行の算出、グループ開閉の指示と適用を両方追う。 */
const REQUIREMENTS: &[RequirementSources] = &[
    RequirementSources {
        requirement_id: TOGGLE.requirement,
        spans: &[
            span(FRAME, 33, 33),
            span(FRAME, 46, 47),
            span(FRAME, 68, 72),
            span(STATUS, 88, 91),
            span(DISPATCH, 105, 105),
            span(PANEL, 21, 25),
            span(STATE, 110, 132),
            span(DIAGNOSTICS, 105, 116),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.problems-panel-close",
        spans: &[span(PANEL, 74, 82), span(PANEL, 21, 23)],
    },
    RequirementSources {
        requirement_id: "diagnostic.problems-scope-open-tabs",
        spans: &[
            span(PANEL, 67, 67),
            span(SCOPE, 15, 35),
            span(SCOPE, 52, 54),
            span(STATE, 112, 117),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.problems-scope-active-tab",
        spans: &[
            span(PANEL, 67, 67),
            span(SCOPE, 15, 35),
            span(SCOPE, 49, 51),
            span(STATE, 118, 121),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.expand-all",
        spans: &[
            span(PANEL, 36, 43),
            span(PANEL, 54, 56),
            span(PANEL, 124, 150),
            span(RENDERER, 25, 30),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.collapse-all",
        spans: &[
            span(PANEL, 44, 52),
            span(PANEL, 54, 56),
            span(PANEL, 124, 150),
            span(RENDERER, 25, 30),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.file-collapse",
        spans: &[span(RENDERER, 25, 30), span(RENDERER, 35, 60)],
    },
    RequirementSources {
        requirement_id: "diagnostic.empty-state",
        spans: &[span(PANEL, 113, 123)],
    },
];

const fn span(path: &'static str, start: usize, end: usize) -> SourceSpan {
    SourceSpan { path, start, end }
}
