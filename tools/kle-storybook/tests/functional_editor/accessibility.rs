use std::collections::{HashMap, HashSet};

use egui::accesskit::{Node, NodeId, Role};

#[derive(Default)]
pub(super) struct Accessibility {
    nodes: HashMap<NodeId, Node>,
    root: Option<NodeId>,
    focus: Option<NodeId>,
}

impl Accessibility {
    pub(super) fn update(&mut self, output: &egui::FullOutput) -> Result<(), String> {
        let update = output
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or("rendered frame omitted AccessKit update")?;
        if let Some(tree) = &update.tree {
            self.root = Some(tree.root);
        }
        self.nodes.extend(update.nodes.iter().cloned());
        self.focus = Some(update.focus);
        self.root.ok_or("AccessKit tree has no root")?;
        Ok(())
    }

    pub(super) fn live_nodes(&self) -> Vec<(NodeId, &Node)> {
        let mut pending: Vec<_> = self.root.into_iter().collect();
        let mut seen = HashSet::new();
        let mut live = Vec::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            if let Some(node) = self.nodes.get(&id) {
                pending.extend(node.children().iter().copied());
                live.push((id, node));
            }
        }
        live.sort_by_key(|(id, _)| *id);
        live
    }

    pub(super) fn focused(&self) -> Option<(Role, Option<&str>)> {
        let node = self.nodes.get(&self.focus?)?;
        Some((node.role(), node.label()))
    }

    pub(super) fn assert_text(&self, expected: &str) -> Result<(), String> {
        let found = self.live_nodes().iter().any(|(_, node)| {
            node.role() == Role::MultilineTextInput && node.value() == Some(expected)
        });
        self.require(found, "AccessKit document text differs from host text")
    }

    pub(super) fn assert_status(&self, expected: &str) -> Result<(), String> {
        let found = self
            .live_nodes()
            .iter()
            .any(|(_, node)| node.label() == Some(expected) || node.value() == Some(expected));
        self.require(found, &format!("AccessKit status missing: {expected:?}"))
    }

    pub(super) fn assert_named(&self, role: Role, label: &str) -> Result<(), String> {
        let found = self
            .live_nodes()
            .iter()
            .any(|(_, node)| node.role() == role && node.label() == Some(label));
        self.require(
            found,
            &format!("AccessKit control missing: {role:?} {label:?}"),
        )
    }

    pub(super) fn assert_field(&self, label: &str, value: &str) -> Result<(), String> {
        let found = self.live_nodes().iter().any(|(_, node)| {
            node.role() == Role::TextInput
                && node.label() == Some(label)
                && node.value() == Some(value)
        });
        self.require(
            found,
            &format!("AccessKit field differs: {label:?}={value:?}"),
        )
    }

    pub(super) fn assert_absent(&self, label: &str) -> Result<(), String> {
        let absent = self
            .live_nodes()
            .iter()
            .all(|(_, node)| node.label() != Some(label));
        self.require(absent, &format!("closed search still exposes {label:?}"))
    }

    fn require(&self, condition: bool, message: &str) -> Result<(), String> {
        if condition {
            return Ok(());
        }
        Err(format!("{message}; {}", self.diagnostic()))
    }

    fn diagnostic(&self) -> String {
        let live: HashSet<_> = self.live_nodes().iter().map(|(id, _)| *id).collect();
        let mut nodes: Vec<_> = self.nodes.iter().collect();
        nodes.sort_by_key(|(id, _)| **id);
        let rows: Vec<_> = nodes
            .into_iter()
            .map(|(id, node)| format!("{id:?} reachable={} {node:?}", live.contains(id)))
            .collect();
        format!(
            "root={:?}, focus={:?}, full_tree={rows:#?}",
            self.root, self.focus
        )
    }
}
