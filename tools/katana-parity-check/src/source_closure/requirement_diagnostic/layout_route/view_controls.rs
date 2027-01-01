use std::path::Path;

use super::super::checkout::read_and_verify;
use super::super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod pins;

const CONTROLS: &str = "crates/katana-ui/src/views/panels/preview/side_panel_tools_inner.rs";
const CODE_PREVIEW: &str = "crates/katana-ui/src/views/panels/preview/tangochou.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const CODE_PREVIEW_CLICK: (usize, usize) = (169, 176);
const CODE_PREVIEW_ACTION_LINE: usize = 175;
const SET_VIEW_MODE_DISPATCH_LINE: usize = 63;

#[derive(serde::Serialize)]
pub(super) struct ViewControlRoutes {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    transitions: Vec<TransitionEvidence>,
}

#[derive(serde::Serialize)]
struct TransitionEvidence {
    requirement_id: &'static str,
    source_candidate_fingerprint: String,
    before: &'static str,
    after: &'static str,
}

struct Transition {
    route: RoutePin,
    before: &'static str,
    after: &'static str,
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<ViewControlRoutes, String> {
    let sources = inspect_sources(pins::SOURCES, |path| read_and_verify(root, path))?;
    let transitions = TRANSITIONS
        .iter()
        .map(|transition| transition.inspect(candidates))
        .collect::<Result<_, _>>()?;
    Ok(ViewControlRoutes {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources,
        transitions,
    })
}

impl Transition {
    fn inspect(
        &self,
        candidates: &StructuredLeafCandidatesReport,
    ) -> Result<TransitionEvidence, String> {
        let candidate = self.route.candidate(candidates)?;
        Ok(TransitionEvidence {
            requirement_id: self.route.requirement,
            source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
            before: self.before,
            after: self.after,
        })
    }
}

const TRANSITIONS: &[Transition] = &[
    Transition {
        route: direct("view.set-mode.split", "SetViewMode", (33, 35), 34, 63),
        before: "CodeOnly / PreviewOnly",
        after: "Split",
    },
    Transition {
        route: direct(
            "view.set-mode.preview-only",
            "SetViewMode",
            (35, 37),
            36,
            63,
        ),
        before: "Split",
        after: "PreviewOnly",
    },
    Transition {
        route: direct(
            "view.split-direction.horizontal-to-vertical",
            "SetSplitDirection",
            (105, 107),
            106,
            61,
        ),
        before: "Horizontal",
        after: "Vertical",
    },
    Transition {
        route: direct(
            "view.split-direction.vertical-to-horizontal",
            "SetSplitDirection",
            (105, 107),
            106,
            61,
        ),
        before: "Vertical",
        after: "Horizontal",
    },
    Transition {
        route: direct(
            "view.pane-order.editor-to-preview-first",
            "SetPaneOrder",
            (124, 130),
            129,
            62,
        ),
        before: "EditorFirst",
        after: "PreviewFirst",
    },
    Transition {
        route: direct(
            "view.pane-order.preview-to-editor-first",
            "SetPaneOrder",
            (124, 130),
            129,
            62,
        ),
        before: "PreviewFirst",
        after: "EditorFirst",
    },
    code_preview_switch("view.set-mode.code-only", "PreviewOnly", "CodeOnly"),
    code_preview_switch("view.set-mode.preview-only", "CodeOnly", "PreviewOnly"),
];

const fn code_preview_switch(
    requirement: &'static str,
    before: &'static str,
    after: &'static str,
) -> Transition {
    Transition {
        route: RoutePin {
            binding_path: CODE_PREVIEW,
            ..direct(
                requirement,
                "SetViewMode",
                CODE_PREVIEW_CLICK,
                CODE_PREVIEW_ACTION_LINE,
                SET_VIEW_MODE_DISPATCH_LINE,
            )
        },
        before,
        after,
    }
}

const fn direct(
    requirement: &'static str,
    action: &'static str,
    branch_lines: (usize, usize),
    construction: usize,
    dispatch: usize,
) -> RoutePin {
    RoutePin {
        requirement,
        action,
        binding_path: CONTROLS,
        branch_lines,
        construction_lines: (construction, construction),
        dispatch_path: DISPATCH,
        dispatch_lines: (dispatch, dispatch),
    }
}
