use crate::source_closure::{
    artifact_model::BranchRecord,
    structured_leaf_candidates::{StructuredLeafCandidate, StructuredLeafCandidatesReport},
};

use super::{
    DISPATCH_END, DISPATCH_PATH, DISPATCH_START, GUARD_END, GUARD_START, HANDLER_PATH, HEADER_PATH,
};

const COLLAPSE_SYMBOL: &str = "impl::handle_action_toggle_collapse_tab_group";
const CONTINUATION_SYMBOL: &str = "impl::apply_collapse_active_doc";
const HEADER_BRANCH_START: usize = 28;
const HEADER_BRANCH_END: usize = 30;
const CONSTRUCTION_LINE: usize = 29;

pub(super) struct MatchedBranches<'a> {
    pub(super) collapsed: &'a BranchRecord,
    pub(super) active_outside: &'a BranchRecord,
    pub(super) missing_active_document: &'a BranchRecord,
}

struct ExpectedBranch {
    path: &'static str,
    symbol: &'static str,
    kind: &'static str,
    start: usize,
    end: usize,
    condition: &'static str,
}

const HEADER: ExpectedBranch = ExpectedBranch {
    path: HEADER_PATH,
    symbol: "impl::show",
    kind: "if_then",
    start: HEADER_BRANCH_START,
    end: HEADER_BRANCH_END,
    condition: "{\n            *tab_action = Some(AppAction::ToggleCollapseTabGroup(self.g.id.clone()));\n        }",
};

const COLLAPSED: ExpectedBranch = ExpectedBranch {
    path: HANDLER_PATH,
    symbol: COLLAPSE_SYMBOL,
    kind: "if_then",
    start: GUARD_START,
    end: GUARD_END,
    condition: "{\n            self.apply_collapse_active_doc(&group_members);\n        }",
};
const ACTIVE_OUTSIDE: ExpectedBranch = ExpectedBranch {
    path: HANDLER_PATH,
    symbol: CONTINUATION_SYMBOL,
    kind: "if",
    start: 78,
    end: 78,
    condition: "!group_members.contains(&path_str)",
};
const MISSING_ACTIVE_DOCUMENT: ExpectedBranch = ExpectedBranch {
    path: HANDLER_PATH,
    symbol: CONTINUATION_SYMBOL,
    kind: "let_else",
    start: 74,
    end: 74,
    condition: "Some(active_doc)",
};

pub(super) fn select_action_candidate(
    report: &StructuredLeafCandidatesReport,
) -> Result<&StructuredLeafCandidate, String> {
    let matches = report
        .candidates
        .iter()
        .filter(|candidate| {
            candidate.requirement_binding.requirement_id == "document.tab-operation-family"
                && candidate.requirement_binding.source_path == HEADER_PATH
                && candidate.requirement_binding.span_start_line == HEADER_BRANCH_START
                && candidate.requirement_binding.span_end_line == HEADER_BRANCH_END
                && candidate.route.action_variant == "ToggleCollapseTabGroup"
                && candidate.route.construction.matches_line_range(
                    HEADER_PATH,
                    CONSTRUCTION_LINE,
                    CONSTRUCTION_LINE,
                )
                && candidate.route.dispatch.matches_line_range(
                    DISPATCH_PATH,
                    DISPATCH_START,
                    DISPATCH_END,
                )
        })
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [candidate] => Ok(candidate),
        _ => Err(format!(
            "expected one exact tab-collapse action candidate, found {}",
            matches.len()
        )),
    }
}

pub(super) fn select_branches(branches: &[BranchRecord]) -> Result<MatchedBranches<'_>, String> {
    Ok(MatchedBranches {
        collapsed: select_branch(branches, &COLLAPSED)?,
        active_outside: select_branch(branches, &ACTIVE_OUTSIDE)?,
        missing_active_document: select_branch(branches, &MISSING_ACTIVE_DOCUMENT)?,
    })
}

pub(super) fn require_header_branch(
    branches: &[BranchRecord],
    candidate: &StructuredLeafCandidate,
) -> Result<(), String> {
    let header = select_branch(branches, &HEADER)?;
    let binding = &candidate.requirement_binding;
    if header.branch_id != binding.branch_id
        || header.source_excerpt_sha256 != binding.source_excerpt_sha256
    {
        return Err("tab-collapse header branch identity changed".into());
    }
    Ok(())
}

fn select_branch<'a>(
    branches: &'a [BranchRecord],
    expected: &ExpectedBranch,
) -> Result<&'a BranchRecord, String> {
    let matches = branches
        .iter()
        .filter(|branch| {
            branch.file == expected.path
                && branch.symbol == expected.symbol
                && branch.kind == expected.kind
                && branch.span.start_line == expected.start
                && branch.span.end_line == expected.end
        })
        .collect::<Vec<_>>();
    let [branch] = matches.as_slice() else {
        return Err(format!(
            "expected one exact catalogue branch {}:{}-{} ({}, {}), found {}",
            expected.path,
            expected.start,
            expected.end,
            expected.symbol,
            expected.kind,
            matches.len()
        ));
    };
    if branch.condition != expected.condition {
        return Err(format!(
            "catalogue branch guard changed at {}:{}-{}",
            expected.path, expected.start, expected.end
        ));
    }
    Ok(branch)
}

#[cfg(test)]
#[path = "selectors/tests.rs"]
mod tests;
