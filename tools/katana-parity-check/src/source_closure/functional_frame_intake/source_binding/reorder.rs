use super::{
    Anchor, FIXED_KATANA_REVISION, FunctionalSourceBinding, SCHEMA, SdkSourceRoot, artifact_hashes,
};
use crate::source_closure::{
    functional_frame_intake::validation::reorder::{EFFECT, ReorderCase},
    requirement_diagnostic::{SAME_SLOT_TRANSFER_START, SAME_SLOT_UNGROUP_START},
};
use std::path::Path;

const TRANSFER_CASE: &str = "tab-drag-same-position-group-transfer";
const UNGROUP_CASE: &str = "tab-drag-same-position-ungroup";
const DECISION: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_reorder.rs";
const TRANSFER_DECISION: Anchor = Anchor {
    path: DECISION,
    start_line: SAME_SLOT_TRANSFER_START,
    end_line: 86,
    marker: "Some(AppAction::ReorderDocument",
};
const UNGROUP_DECISION: Anchor = Anchor {
    path: DECISION,
    start_line: SAME_SLOT_UNGROUP_START,
    end_line: 101,
    marker: "to: src,",
};
const DISPATCH: Anchor = Anchor {
    path: "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    start_line: 35,
    end_line: 39,
    marker: "self.handle_action_reorder_document(from, to, new_group_id)",
};
const TRANSFER_ANCHORS: &[Anchor] = &[
    TRANSFER_DECISION,
    DISPATCH,
    Anchor {
        path: HANDLER,
        start_line: 74,
        end_line: 95,
        marker: "g.members.push(doc_str)",
    },
];
const UNGROUP_ANCHORS: &[Anchor] = &[
    Anchor {
        path: DECISION,
        start_line: 90,
        end_line: 94,
        marker: "Some(None) => {",
    },
    UNGROUP_DECISION,
    DISPATCH,
    Anchor {
        path: HANDLER,
        start_line: 16,
        end_line: 20,
        marker: "self.reorder_documents_same_pos(from, new_group_id);",
    },
    Anchor {
        path: HANDLER,
        start_line: 74,
        end_line: 95,
        marker: "g.members.retain(|m| m != &doc_str);",
    },
];
const EXTRA: &[&str] = &["workspace-before.json", "workspace-after.json", EFFECT];

mod position;

pub(in crate::source_closure::functional_frame_intake) fn build(
    root: &Path,
    case: ReorderCase,
) -> Result<FunctionalSourceBinding, String> {
    let sdk = SdkSourceRoot::open_default()?;
    let (case_id, anchors) = binding_route(case);
    let source = anchors
        .iter()
        .map(|anchor| anchor.read(&sdk))
        .collect::<Result<_, _>>()?;
    Ok(FunctionalSourceBinding {
        schema: SCHEMA.into(),
        case: case_id.into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        source,
        artifacts: artifact_hashes(root, case.stages(), EXTRA)?,
    })
}

fn binding_route(case: ReorderCase) -> (&'static str, &'static [Anchor]) {
    match case {
        ReorderCase::Transfer => (TRANSFER_CASE, TRANSFER_ANCHORS),
        ReorderCase::Ungroup => (UNGROUP_CASE, UNGROUP_ANCHORS),
        ReorderCase::Position => (position::CASE, position::ANCHORS),
    }
}

pub(in crate::source_closure) fn matches_tab_reorder_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
) -> Result<bool, String> {
    matches_reorder_binding(bytes, planned, ReorderCase::Transfer)
}

pub(in crate::source_closure) fn matches_tab_ungroup_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
) -> Result<bool, String> {
    matches_reorder_binding(bytes, planned, ReorderCase::Ungroup)
}

pub(in crate::source_closure) fn matches_tab_position_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
) -> Result<bool, String> {
    matches_reorder_binding(bytes, planned, ReorderCase::Position)
}

fn matches_reorder_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
    case: ReorderCase,
) -> Result<bool, String> {
    let binding: FunctionalSourceBinding =
        serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let (case_id, _) = binding_route(case);
    let decision = match case {
        ReorderCase::Transfer => TRANSFER_DECISION,
        ReorderCase::Ungroup => UNGROUP_DECISION,
        ReorderCase::Position => position::POSITION_DECISION,
    };
    Ok(binding.schema == SCHEMA
        && binding.case == case_id
        && binding.katana_revision == FIXED_KATANA_REVISION
        && (planned.0, planned.1, planned.2)
            == (decision.path, decision.start_line, decision.end_line)
        && binding
            .source
            .iter()
            .filter(|anchor| {
                (
                    anchor.path.as_str(),
                    anchor.start_line,
                    anchor.end_line,
                    anchor.source_sha256.as_str(),
                ) == planned
            })
            .count()
            == 1)
}

#[cfg(test)]
mod ungroup_tests;

#[cfg(test)]
mod tests;
