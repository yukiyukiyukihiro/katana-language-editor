#![cfg(test)]

use super::{Action, Scenario, TestResult, WorkspaceTabOutcome, click, drive, input};
use egui::accesskit::Role;

pub(super) fn recolor() -> Action {
    Action::Recolor {
        id: "g".into(),
        color_hex: "#D94A4A".into(),
    }
}

pub(super) fn assert_queued(scenario: &Scenario, expected: &Action) {
    assert_eq!(
        scenario.owner.borrow().pending_group_popup_action(),
        Some(expected)
    );
    assert!(matches!(scenario.log.drain().as_slice(),
        [WorkspaceTabOutcome::GroupQueued(actual)] if actual == expected));
}

pub(super) fn advance_applied(scenario: &Scenario) -> TestResult {
    assert!(scenario.provider.advance_workspace_update()?);
    let records = scenario.log.drain();
    let [WorkspaceTabOutcome::Group(operation)] = records.as_slice() else {
        return Err(format!("expected applied group operation: {records:?}").into());
    };
    operation.binding_epoch?;
    assert!(
        !operation
            .outcome
            .as_ref()
            .map_err(|error| error.to_string())?
            .has_failed()
    );
    Ok(())
}

pub(super) fn ready_popup(
    scenario: &mut Scenario,
    mut output: egui::FullOutput,
) -> TestResult<egui::FullOutput> {
    for attempt in 0..=6 {
        let mut ready = true;
        for label in super::super::super::CONTROLS {
            ready &= input::center(&output, label, Role::Button)?.is_some();
        }
        if ready {
            return Ok(output);
        }
        if attempt < 6 {
            output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
        }
    }
    Err("popup controls not enabled".into())
}

pub(super) fn text_and_palette_release(scenario: &mut Scenario) -> TestResult {
    let output = scenario.open_header("Group")?;
    let position = input::ready_center(scenario, output, "Group name", Role::TextInput)?;
    click(
        &scenario.context,
        &mut scenario.root,
        position,
        egui::PointerButton::Primary,
    )?;
    input::select_all(scenario)?;
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let point = input::ready_center(scenario, output, "#D94A4A", Role::Button)?;
    press_palette(scenario, point)?;
    let output = drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::Text("Renamed".into()), pointer(point, false)],
    )?;
    assert_text_changed(&output)
}

fn press_palette(scenario: &mut Scenario, point: egui::Pos2) -> TestResult {
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerMoved(point)],
    )?;
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![pointer(point, true)],
    )?;
    Ok(())
}

fn assert_text_changed(output: &egui::FullOutput) -> TestResult {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let editors: Vec<_> = tree
        .nodes
        .iter()
        .filter(|(_, node)| is_renamed_editor(node))
        .collect();
    assert_eq!(
        editors.len(),
        1,
        "same-frame text must reach the popup editor"
    );
    Ok(())
}

fn is_renamed_editor(node: &egui::accesskit::Node) -> bool {
    node.role() == Role::TextInput
        && node.label() == Some("Group name")
        && node.value() == Some("Renamed")
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
