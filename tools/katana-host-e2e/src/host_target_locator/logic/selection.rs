use super::{sha256, tree, HostTargetLocator, HostTargetSelectionError, Node, NodeId, TreeUpdate};
use std::collections::HashMap;

pub(super) fn find_matching_node<'a>(
    locator: &HostTargetLocator,
    update: &'a TreeUpdate,
) -> Result<(NodeId, &'a Node), HostTargetSelectionError> {
    let mut candidates = MatchingCandidates::default();
    let parents = tree::parent_map(update);
    for (node_id, node) in &update.nodes {
        candidates.observe(locator, update, &parents, *node_id, node)?;
    }
    candidates.finish(locator)
}

#[derive(Default)]
struct MatchingCandidates<'a> {
    matching: Option<(NodeId, &'a Node)>,
    role_seen: bool,
    menu_candidate_seen: bool,
}

impl<'a> MatchingCandidates<'a> {
    fn observe(
        &mut self,
        locator: &HostTargetLocator,
        update: &TreeUpdate,
        parents: &HashMap<NodeId, Vec<NodeId>>,
        node_id: NodeId,
        node: &'a Node,
    ) -> Result<(), HostTargetSelectionError> {
        if node.role() != locator.role {
            return Ok(());
        }
        self.role_seen = true;
        if locator.requires_menu_ancestor && !tree::has_menu_ancestor(node_id, update, parents) {
            return Ok(());
        }
        self.menu_candidate_seen = true;
        let name = node
            .label()
            .filter(|value| !value.is_empty())
            .ok_or(HostTargetSelectionError::AccessibleNameMissing)?;
        if !locator
            .accessible_name_candidates
            .iter()
            .any(|digest| sha256(name.as_bytes()) == *digest)
        {
            return Ok(());
        }
        if self.matching.replace((node_id, node)).is_some() {
            return Err(HostTargetSelectionError::AmbiguousTarget);
        }
        Ok(())
    }

    fn finish(
        self,
        locator: &HostTargetLocator,
    ) -> Result<(NodeId, &'a Node), HostTargetSelectionError> {
        self.matching.ok_or_else(|| {
            if locator.requires_menu_ancestor && self.role_seen && !self.menu_candidate_seen {
                HostTargetSelectionError::MenuAncestorMissing
            } else if self.role_seen {
                HostTargetSelectionError::AccessibleNameMismatch
            } else {
                HostTargetSelectionError::MissingTarget
            }
        })
    }
}
