use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod back_to_top;
mod pins;

const RAIL: &str = "crates/katana-ui/src/views/panels/preview/side_panels.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const SECONDARY: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const TERTIARY: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const TOC: &str = "crates/katana-ui/src/views/panels/preview/side_panel_toc.rs";
const REFRESH: &str = "crates/katana-ui/src/app/action/refresh_content.rs";

#[derive(serde::Serialize)]
pub(super) struct PreviewSideRailRoutes {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    direct_candidates: Vec<DirectCandidate>,
    back_to_top: back_to_top::BackToTopRoute,
    toc_requirements: [&'static str; 2],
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
) -> Result<PreviewSideRailRoutes, String> {
    let sources = inspect_sources(pins::SOURCES, |path| read_and_verify(root, path))?;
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
    Ok(PreviewSideRailRoutes {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        direct_candidates,
        back_to_top: back_to_top::audit(root)?,
        toc_requirements: [
            "preview.side-rail.toc-capability",
            "preview.toc.hover-cooldown",
        ],
    })
}

const ROUTES: &[RoutePin] = &[
    route(
        "preview.side-rail.toc-toggle",
        "ToggleToc",
        (55, 62),
        56,
        DISPATCH,
        (88, 88),
    ),
    route(
        "preview.side-rail.refresh-manual",
        "RefreshDocument",
        (72, 74),
        73,
        DISPATCH,
        (79, 81),
    ),
    route(
        "preview.side-rail.search-toggle",
        "ToggleDocSearch",
        (84, 86),
        85,
        SECONDARY,
        (89, 101),
    ),
    route(
        "preview.side-rail.export-panel",
        "ToggleExportPanel",
        (96, 98),
        97,
        DISPATCH,
        (84, 84),
    ),
    route(
        "preview.side-rail.story-panel",
        "ToggleStoryPanel",
        (108, 110),
        109,
        DISPATCH,
        (85, 85),
    ),
    route(
        "preview.side-rail.tools-panel",
        "ToggleToolsPanel",
        (120, 122),
        121,
        DISPATCH,
        (86, 86),
    ),
    route(
        "preview.side-rail.meta-info",
        "ShowMetaInfo",
        (134, 136),
        135,
        TERTIARY,
        (21, 21),
    ),
];

const fn route(
    requirement: &'static str,
    action: &'static str,
    branch_lines: (usize, usize),
    construction: usize,
    dispatch_path: &'static str,
    dispatch_lines: (usize, usize),
) -> RoutePin {
    RoutePin {
        requirement,
        action,
        binding_path: RAIL,
        branch_lines,
        construction_lines: (construction, construction),
        dispatch_path,
        dispatch_lines,
    }
}
