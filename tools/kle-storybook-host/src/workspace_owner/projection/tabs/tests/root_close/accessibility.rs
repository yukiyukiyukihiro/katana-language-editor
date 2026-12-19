#![cfg(test)]

use super::super::{TestResult, ax_diagnostic};

pub(super) fn verify_editor_text(output: &egui::FullOutput, expected: &str) -> TestResult {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("AX tree missing")?;
    assert!(tree.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput && node.value() == Some(expected)
    }));
    Ok(())
}

pub(super) fn verify_tab_roles(output: &egui::FullOutput, names: &[&str]) -> TestResult {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("AX tree missing")?;
    for name in ["a.md", "missing.md", "b.md"] {
        let active = names.first() == Some(&name);
        let present = names.contains(&name);
        for (role, expected) in [
            (egui::accesskit::Role::Label, usize::from(active)),
            (
                egui::accesskit::Role::Button,
                usize::from(present && !active),
            ),
        ] {
            assert_role(tree, name, role, expected);
        }
    }
    Ok(())
}

fn assert_role(
    tree: &egui::accesskit::TreeUpdate,
    name: &str,
    role: egui::accesskit::Role,
    expected: usize,
) {
    let count = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == role && ax_diagnostic::node_label(node) == Some(name))
        .count();
    assert_eq!(
        count,
        expected,
        "tab {name:?} role {role:?}; actual named AX nodes: {}",
        ax_diagnostic::named_nodes(tree)
    );
}
