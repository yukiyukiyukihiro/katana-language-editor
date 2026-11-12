use std::path::Path;

use super::super::checkout::read_and_verify;
use super::super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use super::{RequirementSources, span};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod host_pins;
mod panel_pins;
use host_pins::{APPLY, DISPATCH, DOCUMENT, DOCUMENT_EDIT, LINTER, REVIEW, TERTIARY};
use panel_pins::{BULK, MODEL, PANEL, PREVIEW, RENDERER};

#[derive(serde::Serialize)]
pub(super) struct DiagnosticEffects {
    sources: Vec<SourceEvidence>,
    requirements: &'static [RequirementSources],
    direct_candidates: Vec<DirectCandidate>,
    documentation_source_outcome: &'static str,
}

#[derive(serde::Serialize)]
struct DirectCandidate {
    requirement_id: &'static str,
    action_variant: &'static str,
    source_candidate_fingerprint: String,
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<DiagnosticEffects, String> {
    let read = |path: &str| read_and_verify(root, path);
    let mut sources = inspect_sources(panel_pins::SOURCES, read)?;
    sources.extend(inspect_sources(host_pins::SOURCES, read)?);
    let direct_candidates = ROUTES
        .iter()
        .map(|route| {
            let candidate = route.candidate(candidates)?;
            Ok(DirectCandidate {
                requirement_id: route.requirement,
                action_variant: route.action,
                source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(DiagnosticEffects {
        sources,
        requirements: REQUIREMENTS,
        direct_candidates,
        documentation_source_outcome: "in_app_virtual_document_preview_or_fetch_error",
    })
}

const JUMP: &str = "diagnostic.row-select-jump";
const DOCS: &str = "diagnostic.docs-request";
const VISIBLE: &str = "diagnostic.fix-all-visible";
const FILE: &str = "diagnostic.fix-file";
const ENTRY: &str = "diagnostic.fix-entry";
const FIX: &str = "ApplyLintFixesForFiles";
const FIX_DISPATCH_LINES: (usize, usize) = (63, 65);

const ROUTES: &[RoutePin] = &[
    RoutePin {
        requirement: JUMP,
        action: "SelectDocumentAndJump",
        binding_path: RENDERER,
        branch_lines: (136, 142),
        construction_lines: (137, 141),
        dispatch_path: DISPATCH,
        dispatch_lines: (36, 40),
    },
    RoutePin {
        requirement: DOCS,
        action: "OpenLinterDoc",
        binding_path: RENDERER,
        branch_lines: (155, 160),
        construction_lines: (156, 159),
        dispatch_path: TERTIARY,
        dispatch_lines: (90, 92),
    },
    fix(VISIBLE, PANEL, (100, 105), (102, 104)),
    fix(FILE, RENDERER, (42, 46), (43, 45)),
    fix(ENTRY, RENDERER, (175, 183), (176, 182)),
];

const fn fix(
    requirement: &'static str,
    binding_path: &'static str,
    branch_lines: (usize, usize),
    construction_lines: (usize, usize),
) -> RoutePin {
    RoutePin {
        requirement,
        action: FIX,
        binding_path,
        branch_lines,
        construction_lines,
        dispatch_path: DISPATCH,
        dispatch_lines: FIX_DISPATCH_LINES,
    }
}

/* WHY: 修正操作のクリックはレビューを開き、本文・Undo・再描画への反映はレビュー確定後に起こる。 */
const REQUIREMENTS: &[RequirementSources] = &[
    RequirementSources {
        requirement_id: JUMP,
        spans: &[
            span(RENDERER, 130, 142),
            span(DISPATCH, 36, 40),
            span(DOCUMENT, 154, 167),
        ],
    },
    RequirementSources {
        requirement_id: DOCS,
        spans: &[
            span(RENDERER, 153, 161),
            span(TERTIARY, 90, 92),
            span(LINTER, 12, 24),
            span(LINTER, 55, 76),
            span(LINTER, 87, 112),
        ],
    },
    RequirementSources {
        requirement_id: VISIBLE,
        spans: &[
            span(PANEL, 83, 105),
            span(BULK, 20, 50),
            span(DOCUMENT_EDIT, 99, 105),
            span(REVIEW, 70, 92),
            span(REVIEW, 123, 148),
            span(APPLY, 55, 99),
        ],
    },
    RequirementSources {
        requirement_id: FILE,
        spans: &[
            span(RENDERER, 33, 45),
            span(BULK, 37, 66),
            span(DOCUMENT_EDIT, 99, 105),
            span(REVIEW, 70, 92),
            span(REVIEW, 123, 148),
            span(APPLY, 55, 99),
        ],
    },
    RequirementSources {
        requirement_id: ENTRY,
        spans: &[
            span(RENDERER, 166, 184),
            span(DOCUMENT_EDIT, 99, 105),
            span(REVIEW, 70, 92),
            span(REVIEW, 123, 148),
            span(APPLY, 55, 99),
        ],
    },
    RequirementSources {
        requirement_id: "diagnostic.fix-preview",
        spans: &[
            span(RENDERER, 166, 174),
            span(PREVIEW, 27, 44),
            span(PREVIEW, 68, 76),
            span(MODEL, 1, 1),
            span(MODEL, 14, 52),
        ],
    },
];
