#![cfg(test)]

use egui::accesskit::{Node, Role, TreeUpdate};

pub(super) fn node_label(node: &Node) -> Option<&str> {
    node.label()
}

pub(super) fn missing_control(tree: &TreeUpdate, role: Role, label: &str) -> String {
    format!(
        "AX control missing: requested role={role:?}, label={label:?}; actual named nodes: {}",
        named_nodes(tree)
    )
}

pub(super) fn named_nodes(tree: &TreeUpdate) -> String {
    let mut output = String::new();
    let mut count = 0;
    for (id, node) in &tree.nodes {
        let Some(label) = node_label(node) else {
            continue;
        };
        if count == 60 {
            output.push_str("; ... (truncated at 60)");
            break;
        }
        if count > 0 {
            output.push_str("; ");
        }
        output.push_str(&format!("id={id:?} {}", describe(node, label)));
        count += 1;
    }
    if count == 0 {
        output.push_str("<none>");
    }
    output
}

fn describe(node: &Node, label: &str) -> String {
    format!(
        "role={:?} label={label:?} bounds={:?} disabled={}",
        node.role(),
        node.bounds(),
        node.is_disabled()
    )
}
