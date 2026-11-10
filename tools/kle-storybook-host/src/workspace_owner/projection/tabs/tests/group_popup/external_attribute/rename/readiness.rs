#![cfg(test)]

use super::super::super::{Scenario, TestResult, drive};
use egui::accesskit::{Node, Role};

pub(super) fn ready_center(
    scenario: &mut Scenario,
    mut output: egui::FullOutput,
    label: &str,
    role: Role,
) -> TestResult<egui::Pos2> {
    for attempt in 0..=6 {
        if let Some(position) = find_center(&output, label, role)? {
            return Ok(position);
        }
        if attempt < 6 {
            output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
        }
    }
    Err(format!("AX control not ready: {label}").into())
}

fn find_center(
    output: &egui::FullOutput,
    label: &str,
    role: Role,
) -> TestResult<Option<egui::Pos2>> {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let mut nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| matches_node(node, label, role));
    let Some((_, node)) = nodes.next() else {
        return Ok(None);
    };
    assert!(nodes.next().is_none(), "AX control must be unique: {label}");
    let Some(rect) = node.bounds().filter(|_| !node.is_disabled()) else {
        return Ok(None);
    };
    if rect.x0 >= rect.x1 || rect.y0 >= rect.y1 {
        return Ok(None);
    }
    Ok(Some(egui::Pos2::new(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    )))
}

fn matches_node(node: &Node, label: &str, role: Role) -> bool {
    node.role() == role && node.label() == Some(label)
}

pub(super) fn text_input_value(output: &egui::FullOutput, label: &str) -> TestResult<String> {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let mut values = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| input_value(node, label));
    let value = values.next().ok_or("popup name input missing")?;
    assert!(values.next().is_none(), "popup name input must be unique");
    Ok(value.to_owned())
}

fn input_value<'a>(node: &'a Node, label: &str) -> Option<&'a str> {
    (node.role() == Role::TextInput && node.label() == Some(label))
        .then(|| node.value())
        .flatten()
}

pub(super) fn select_all(scenario: &mut Scenario) -> TestResult {
    let modifiers = egui::Modifiers {
        command: true,
        ..Default::default()
    };
    for pressed in [true, false] {
        drive(
            &scenario.context,
            &mut scenario.root,
            vec![egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }],
        )?;
    }
    Ok(())
}
