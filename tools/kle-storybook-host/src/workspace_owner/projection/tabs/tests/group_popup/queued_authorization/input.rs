#![cfg(test)]

use super::{Action, Scenario, TestResult};
use crate::workspace_owner::projection::tabs::tests::root_membership::{click, drive};
use egui::accesskit::{Node, Role};

pub(super) fn enqueue(scenario: &mut Scenario, action: &Action) -> TestResult {
    let output = scenario.open_header("Group")?;
    let (label, role) = match action {
        Action::Rename { .. } => ("Group name", Role::TextInput),
        Action::Recolor { .. } => ("#D94A4A", Role::Button),
        Action::Ungroup { .. } => ("Ungroup", Role::Button),
        Action::Close { .. } => ("Close Group", Role::Button),
        _ => return Err("unsupported popup action".into()),
    };
    let position = ready_center(scenario, output, label, role)?;
    click(
        &scenario.context,
        &mut scenario.root,
        position,
        egui::PointerButton::Primary,
    )?;
    if matches!(action, Action::Rename { .. }) {
        enter_name(scenario)?;
    }
    Ok(())
}

pub(super) fn ready_center(
    scenario: &mut Scenario,
    mut output: egui::FullOutput,
    label: &str,
    role: Role,
) -> TestResult<egui::Pos2> {
    for attempt in 0..=6 {
        if let Some(position) = center(&output, label, role)? {
            return Ok(position);
        }
        if attempt < 6 {
            output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
        }
    }
    Err(format!("AX control not enabled: {label}").into())
}

pub(super) fn center(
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
    Ok(valid_center(rect))
}

fn valid_center(rect: egui::accesskit::Rect) -> Option<egui::Pos2> {
    if ![rect.x0, rect.y0, rect.x1, rect.y1]
        .iter()
        .all(|v| v.is_finite())
        || rect.x0 >= rect.x1
        || rect.y0 >= rect.y1
    {
        return None;
    }
    Some(egui::Pos2::new(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}

fn matches_node(node: &Node, label: &str, role: Role) -> bool {
    node.role() == role && node.label() == Some(label)
}

fn enter_name(scenario: &mut Scenario) -> TestResult {
    select_all(scenario)?;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::Text("Renamed".into())],
    )?;
    for _ in 0..6 {
        if scenario
            .owner
            .borrow()
            .pending_group_popup_action()
            .is_some()
        {
            break;
        }
        drive(&scenario.context, &mut scenario.root, Vec::new())?;
    }
    Ok(())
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
