#![cfg(test)]

use super::super::TestResult;
use egui::accesskit::{Action, Node, Role, TreeId};

pub(super) fn request_for_button(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    viewport: egui::Rect,
) -> TestResult<egui::Event> {
    let node = unique_enabled_button(tree, label)?;
    let bounds = node.bounds().ok_or("AX button has no bounds")?;
    assert!(
        [bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .iter()
            .all(|value| value.is_finite())
    );
    assert!(bounds.x0 < bounds.x1 && bounds.y0 < bounds.y1);
    assert!(bounds.x0 >= f64::from(viewport.min.x) && bounds.y0 >= f64::from(viewport.min.y));
    assert!(bounds.x1 <= f64::from(viewport.max.x) && bounds.y1 <= f64::from(viewport.max.y));
    let target_node = tree
        .nodes
        .iter()
        .find_map(|(id, candidate)| std::ptr::eq(candidate, node).then_some(*id))
        .ok_or("AX button id missing")?;
    Ok(egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        },
    ))
}

fn unique_enabled_button<'a>(
    tree: &'a egui::accesskit::TreeUpdate,
    label: &str,
) -> TestResult<&'a Node> {
    let mut matches = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| is_named_button(node, label).then_some(node));
    let node = matches
        .next()
        .ok_or_else(|| format!("missing AX button: {label}"))?;
    if matches.next().is_some() {
        return Err(format!("AX button is not unique: {label}").into());
    }
    if !node.supports_action(Action::Click) {
        return Err(format!("AX button cannot Click: {label}").into());
    }
    if node.is_disabled() {
        return Err(format!("AX button is disabled: {label}").into());
    }
    Ok(node)
}

fn is_named_button(node: &Node, label: &str) -> bool {
    node.role() == Role::Button && node.label() == Some(label)
}
