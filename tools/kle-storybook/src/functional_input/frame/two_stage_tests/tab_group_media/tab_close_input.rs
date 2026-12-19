#![cfg(test)]

use super::{Fixture, FunctionalRunState, TestResult};
use crate::functional_input::ObservedFrame;
use egui::accesskit::{Role, TreeUpdate};

pub(super) fn choose(
    fixture: &mut Fixture,
    anchor_label: &str,
    menu_label: &str,
) -> TestResult<ObservedFrame<()>> {
    let initial = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = initial.accesskit.as_ref().ok_or("missing tab AX tree")?;
    let anchor = center(tree, anchor_label)?;
    fixture.host.input_frame(
        pointer(anchor, egui::PointerButton::Secondary, true),
        |_| Ok(()),
    )?;
    let menu = fixture.host.input_observed_frame(
        pointer(anchor, egui::PointerButton::Secondary, false),
        |_| Ok(()),
    )?;
    let menu_tree = menu.accesskit.as_ref().ok_or("missing KUC menu AX tree")?;
    let item = menu_item_center(menu_tree, menu_label, tree_bottom(tree, anchor_label)?)?;
    click_primary(fixture, item)
}

fn click_primary(fixture: &mut Fixture, item: egui::Pos2) -> TestResult<ObservedFrame<()>> {
    fixture.host.input_frame(
        pointer(item, egui::PointerButton::Primary, true),
        |_| Ok(()),
    )?;
    let frame = fixture
        .host
        .input_observed_frame(pointer(item, egui::PointerButton::Primary, false), |_| {
            Ok(())
        })?;
    Ok(frame)
}

fn pointer(pos: egui::Pos2, button: egui::PointerButton, pressed: bool) -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    input.events = vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    input
}

fn center(tree: &TreeUpdate, label: &str) -> TestResult<egui::Pos2> {
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.role(), Role::Button | Role::Label) && node.label() == Some(label)
        })
        .filter_map(|(_, node)| node.bounds())
        .collect::<Vec<_>>();
    let [rect] = nodes.as_slice() else {
        return Err(format!("expected one AX tab for {label}").into());
    };
    Ok(egui::pos2(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}

fn tree_bottom(tree: &TreeUpdate, label: &str) -> TestResult<f64> {
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.role(), Role::Button | Role::Label) && node.label() == Some(label)
        })
        .filter_map(|(_, node)| node.bounds())
        .collect::<Vec<_>>();
    let [rect] = nodes.as_slice() else {
        return Err(format!("expected one AX tab for {label}").into());
    };
    Ok(rect.y1)
}

fn menu_item_center(tree: &TreeUpdate, label: &str, bottom: f64) -> TestResult<egui::Pos2> {
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Button && node.label() == Some(label))
        .filter_map(|(_, node)| node.bounds())
        .filter(|rect| rect.y0 >= bottom)
        .collect::<Vec<_>>();
    let [rect] = nodes.as_slice() else {
        return Err(format!("expected one KUC menu item for {label}").into());
    };
    Ok(egui::pos2(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}
