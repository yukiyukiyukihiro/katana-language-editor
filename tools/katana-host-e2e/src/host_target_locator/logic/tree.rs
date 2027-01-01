use accesskit::{NodeId, Role, TreeUpdate};
use std::collections::HashMap;

pub(super) fn parent_map(update: &TreeUpdate) -> HashMap<NodeId, Vec<NodeId>> {
    let mut parents = HashMap::new();
    for (parent_id, node) in &update.nodes {
        for child_id in node.children() {
            parents
                .entry(*child_id)
                .or_insert_with(Vec::new)
                .push(*parent_id);
        }
    }
    parents
}

pub(super) fn has_menu_ancestor(
    node_id: NodeId,
    update: &TreeUpdate,
    parents: &HashMap<NodeId, Vec<NodeId>>,
) -> bool {
    let mut current = vec![node_id];
    let mut visited = Vec::new();
    while let Some(id) = current.pop() {
        if visited.contains(&id) {
            return false;
        }
        visited.push(id);
        for parent_id in parents.get(&id).into_iter().flatten() {
            let Some(parent) = update
                .nodes
                .iter()
                .find_map(|(candidate, node)| (*candidate == *parent_id).then_some(node))
            else {
                return false;
            };
            if parent.role() == Role::Menu {
                return true;
            }
            current.push(*parent_id);
        }
    }
    false
}
