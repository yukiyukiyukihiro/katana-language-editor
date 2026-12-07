use super::{Anchor, DECISION, DISPATCH, HANDLER};
use crate::source_closure::requirement_diagnostic::REORDER_START;

pub(super) const CASE: &str = "tab-drag-different-position-ungroup";
pub(super) const POSITION_DECISION: Anchor = Anchor {
    path: DECISION,
    start_line: REORDER_START,
    end_line: 65,
    marker: "to: to_physical,",
};
pub(super) const ANCHORS: &[Anchor] = &[
    POSITION_DECISION,
    DISPATCH,
    Anchor {
        path: HANDLER,
        start_line: 13,
        end_line: 20,
        marker: "self.reorder_documents_different_pos(from, to, new_group_id);",
    },
    Anchor {
        path: HANDLER,
        start_line: 29,
        end_line: 55,
        marker: "g.members.retain(|m| m != &doc_str);",
    },
    Anchor {
        path: HANDLER,
        start_line: 56,
        end_line: 71,
        marker: "self.state.document.active_doc_idx = Some(new_idx);",
    },
];

#[cfg(test)]
mod tests {
    use super::super::{ReorderCase, SdkSourceRoot, binding_route};
    use super::*;

    #[test]
    fn position_binding_uses_physical_insertion_not_same_slot() -> Result<(), String> {
        let (case, anchors) = binding_route(ReorderCase::Position);
        assert_eq!(case, "tab-drag-different-position-ungroup");
        let [decision, dispatch, branch, membership, active] = anchors else {
            return Err(
                "position route must cover construction, dispatch, and host effects".into(),
            );
        };
        assert_eq!((decision.start_line, decision.end_line), (61, 65));
        assert_eq!(dispatch.path, DISPATCH.path);
        assert_eq!((branch.start_line, branch.end_line), (13, 20));
        assert_eq!((membership.start_line, active.end_line), (29, 71));
        let sdk = SdkSourceRoot::open_default()?;
        for anchor in anchors {
            anchor.read(&sdk)?;
        }
        Ok(())
    }
}
