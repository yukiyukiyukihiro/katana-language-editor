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
mod tests {
    use super::*;

    #[test]
    fn ungroup_binding_reads_the_fixed_drop_branch_and_reorder_path() -> Result<(), String> {
        let (case, anchors) = binding_route(ReorderCase::Ungroup);
        let [branch, decision, dispatch, same_slot, removal] = anchors else {
            return Err(
                "ungroup must bind the drop branch, decision, dispatch and removal path".into(),
            );
        };
        assert_eq!(case, "tab-drag-same-position-ungroup");
        assert_eq!((branch.start_line, branch.end_line), (90, 94));
        assert_eq!(branch.marker, "Some(None) => {");
        assert_eq!((decision.start_line, decision.end_line), (95, 101));
        assert_eq!(decision.marker, "to: src,");
        assert_eq!(dispatch.path, DISPATCH.path);
        assert_eq!(same_slot.path, HANDLER);
        assert_eq!(removal.marker, "g.members.retain(|m| m != &doc_str);");
        let sdk = SdkSourceRoot::open_default()?;
        for anchor in anchors {
            anchor.read(&sdk)?;
        }
        Ok(())
    }

    #[test]
    fn transfer_binding_rejects_ungroup_case_and_decision_span() -> Result<(), String> {
        let mut binding = FunctionalSourceBinding {
            schema: SCHEMA.into(),
            case: UNGROUP_CASE.into(),
            katana_revision: FIXED_KATANA_REVISION.into(),
            source: vec![super::super::SourceAnchor {
                path: DECISION.into(),
                start_line: SAME_SLOT_UNGROUP_START,
                end_line: 101,
                source_sha256: "sha256:file".into(),
                excerpt_sha256: "sha256:excerpt".into(),
            }],
            artifacts: Default::default(),
        };
        let matches = |binding: &FunctionalSourceBinding, start, end| {
            let bytes = serde_json::to_vec(binding).map_err(|error| error.to_string())?;
            matches_tab_reorder_binding(&bytes, (DECISION, start, end, "sha256:file"))
        };
        assert!(!matches(&binding, 95, 101)?);
        binding.case = TRANSFER_CASE.into();
        assert!(!matches(&binding, 95, 101)?);
        binding.source[0].start_line = TRANSFER_DECISION.start_line;
        binding.source[0].end_line = TRANSFER_DECISION.end_line;
        assert!(matches(&binding, 80, 86)?);
        binding.case = UNGROUP_CASE.into();
        assert!(!matches(&binding, 80, 86)?);
        Ok(())
    }
}
