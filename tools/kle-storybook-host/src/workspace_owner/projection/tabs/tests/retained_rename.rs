#![cfg(test)]

use super::super::fixture;
use super::{Scenario, TestResult, drive};
use katana_language_editor::HostProjectionProvider;

#[path = "retained_rename/continuous.rs"]
mod continuous;

#[path = "retained_rename/external_change.rs"]
mod external_change;

#[path = "retained_rename/phase_observation.rs"]
mod phase_observation;

#[path = "retained_rename/request_generation.rs"]
mod request_generation;

fn normal_frame_with_events(
    scenario: &mut Scenario,
    events: Vec<egui::Event>,
) -> TestResult<egui::FullOutput> {
    let pending_open = scenario.owner.borrow_mut().poll_pending_document_open()?;
    pending_open.binding_epoch?;
    assert!(pending_open.outcome.popped.is_none());
    scenario.provider.advance_workspace_update()?;
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("normal lease: {error:?}"))?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    drive(&scenario.context, &mut scenario.root, events)
}

fn normal_frame(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    normal_frame_with_events(scenario, Vec::new())
}

pub(super) fn select_all(scenario: &mut Scenario) -> TestResult {
    let modifiers = egui::Modifiers {
        command: true,
        ..Default::default()
    };
    for pressed in [true, false] {
        normal_frame_with_events(
            scenario,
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

pub(super) fn replace_editor_text(scenario: &mut Scenario, name: &str) -> TestResult {
    select_all(scenario)?;
    let event = if name.is_empty() {
        egui::Event::Key {
            key: egui::Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    } else {
        egui::Event::Text(name.into())
    };
    normal_frame_with_events(scenario, vec![event])?;
    Ok(())
}

pub(super) fn assert_group_name(scenario: &Scenario, name: &str) {
    assert_eq!(scenario.owner.borrow().view().groups.groups()[0].name, name);
}

#[test]
fn normal_provider_resynchronization_preserves_committed_inline_start() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.pending_inline_rename_group = Some("g".into());
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    let groups = scenario.owner.borrow().view().groups.groups().to_vec();
    let output = phase_observation::normal_start(&mut scenario)?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    assert_editor(&output, "Group", true)?;
    assert_eq!(scenario.owner.borrow().view().groups.groups(), groups);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

pub(super) fn assert_editor(output: &egui::FullOutput, name: &str, expected: bool) -> TestResult {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing normal root AX update")?;
    let editors = tree
        .nodes
        .iter()
        .filter(|(_, node)| is_group_editor(node))
        .collect::<Vec<_>>();
    assert_eq!(editors.len(), usize::from(expected));
    if let [(id, editor)] = editors.as_slice() {
        assert_eq!(editor.value(), Some(name));
        assert_eq!(*id, tree.focus);
    }
    Ok(())
}

fn is_group_editor(node: &egui::accesskit::Node) -> bool {
    node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name")
}

fn editor_focus_id(output: &egui::FullOutput) -> TestResult<u64> {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX update")?;
    Ok(tree.focus.0)
}

fn assert_editor_id(output: &egui::FullOutput, name: &str, expected: u64) -> TestResult {
    assert_editor(output, name, true)?;
    assert_eq!(editor_focus_id(output)?, expected);
    Ok(())
}
