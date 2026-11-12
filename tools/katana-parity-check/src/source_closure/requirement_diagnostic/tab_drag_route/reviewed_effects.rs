use super::super::reviewed_source::{
    RoutePin, SourcePin, required_source, verify_available_sources,
};
use crate::source_closure::structured_leaf_candidates::{
    StructuredLeafCandidate, StructuredLeafCandidatesReport,
};

const REQUIREMENT: &str = "document.tab-operation-family";
const DECISION: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_reorder.rs";

pub(in crate::source_closure) const REORDER_START: usize = 61;
pub(in crate::source_closure) const SAME_SLOT_TRANSFER_START: usize = 80;
pub(in crate::source_closure) const SAME_SLOT_UNGROUP_START: usize = 95;

const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: DECISION,
        sha256: "sha256:cc6b599ffe444248d2d615d58371a5771192d9687ecaf7b6a3943328d26df8f3",
        lines: &[
            (60, "if src != to_physical && src + 1 != to_physical {"),
            (61, "return Some(AppAction::ReorderDocument {"),
            (74, "Some(Some(g_id)) => {"),
            (80, "if !in_group {"),
            (81, "Some(AppAction::ReorderDocument {"),
            (83, "to: src,"),
            (90, "Some(None) => {"),
            (95, "if in_any {"),
            (96, "Some(AppAction::ReorderDocument {"),
            (98, "to: src,"),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[(
            39,
            "} => self.handle_action_reorder_document(from, to, new_group_id),",
        )],
    },
    SourcePin {
        path: HANDLER,
        sha256: "sha256:073fd252102a0052c3445207754d1bb544102efc7ec870edd5fff2e504109ef7",
        lines: &[
            (
                14,
                "self.reorder_documents_different_pos(from, to, new_group_id);",
            ),
            (16, "self.reorder_documents_same_pos(from, new_group_id);"),
            (20, "self.save_workspace_state();"),
            (
                57,
                "self.state.document.open_documents.insert(actual_to, doc);",
            ),
            (81, "g.members.retain(|m| m != &doc_str);"),
            (94, "g.members.push(doc_str);"),
        ],
    },
];

const ROUTES: &[RoutePin] = &[
    RoutePin {
        requirement: REQUIREMENT,
        action: "ReorderDocument",
        binding_path: DECISION,
        branch_lines: (REORDER_START, 65),
        construction_lines: (61, 65),
        dispatch_path: DISPATCH,
        dispatch_lines: (35, 39),
    },
    RoutePin {
        requirement: REQUIREMENT,
        action: "ReorderDocument",
        binding_path: DECISION,
        branch_lines: (SAME_SLOT_TRANSFER_START, 86),
        construction_lines: (81, 85),
        dispatch_path: DISPATCH,
        dispatch_lines: (35, 39),
    },
    RoutePin {
        requirement: REQUIREMENT,
        action: "ReorderDocument",
        binding_path: DECISION,
        branch_lines: (SAME_SLOT_UNGROUP_START, 101),
        construction_lines: (96, 100),
        dispatch_path: DISPATCH,
        dispatch_lines: (35, 39),
    },
];

pub(in crate::source_closure) fn reviewed_tab_drag_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    verify_available_sources(SOURCES, sources)?;
    super::verify(
        required_source(sources, super::CALLER)?,
        required_source(sources, super::WRAPPER)?,
        required_source(sources, super::ROUTE)?,
    )?;
    ROUTES.iter().map(|route| route.candidate(report)).collect()
}
