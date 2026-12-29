#![cfg(test)]

use super::super::{click, create_menu::has_button, unique_center};
use super::{Scenario, TestResult, assert_editor, drive, fixture, project_candidate};

#[path = "rearm/requested_menu.rs"]
mod requested_menu;

fn requested_scenario() -> TestResult<Scenario> {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.pending_inline_rename_group = Some("g".into());
        Ok(())
    })?;
    Scenario::from_case(case)
}
fn project_and_show(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    project_candidate(scenario, Some(true))?;
    drive(&scenario.context, &mut scenario.root, Vec::new())?;
    drive(&scenario.context, &mut scenario.root, Vec::new())
}
fn close_requested_editor(scenario: &mut Scenario) -> TestResult {
    let output = project_and_show(scenario)?;
    assert_editor(&output, "Group", true)?;
    let position = unique_center(&output, "a.md", egui::accesskit::Role::Label)?;
    let closed = click(
        &scenario.context,
        &mut scenario.root,
        position,
        egui::PointerButton::Primary,
    )?;
    assert_editor(&closed, "Group", false)
}
#[test]
fn acknowledged_request_does_not_reopen_closed_editor() -> TestResult {
    let mut scenario = requested_scenario()?;
    close_requested_editor(&mut scenario)?;
    for _ in 0..2 {
        let output = project_and_show(&mut scenario)?;
        assert_editor(&output, "Group", false)?;
        assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
        assert!(scenario.log.drain().is_empty());
        assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    }
    Ok(())
}
#[test]
fn acknowledged_request_can_be_rearmed_on_the_same_retained_root() -> TestResult {
    let mut scenario = requested_scenario()?;
    close_requested_editor(&mut scenario)?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    let without_request = project_and_show(&mut scenario)?;
    assert_editor(&without_request, "Group", false)?;
    scenario.owner.borrow_mut().pending_inline_rename_group = Some("g".into());
    let rearmed = project_and_show(&mut scenario)?;
    assert_editor(&rearmed, "Group", true)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    let receipt = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    assert_editor(&receipt, "Group", true)?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}
fn open_tab_menu(scenario: &mut Scenario) -> TestResult {
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let position = unique_center(&output, "a.md", egui::accesskit::Role::Label)?;
    let menu = click(
        &scenario.context,
        &mut scenario.root,
        position,
        egui::PointerButton::Secondary,
    )?;
    assert!(has_button(&menu, "Close Others")?);
    assert_editor(&menu, "Group", false)
}
#[test]
fn rename_changes_queue_empty_and_unicode_names_without_submit() -> TestResult {
    for name in ["", "日本語⭐️"] {
        assert_rename_name_is_queued_without_submit(name)?;
    }
    Ok(())
}
fn assert_rename_name_is_queued_without_submit(name: &str) -> TestResult {
    let mut scenario = requested_scenario()?;
    assert_editor(&project_and_show(&mut scenario)?, "Group", true)?;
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
    drive(
        &scenario.context,
        &mut scenario.root,
        vec![rename_event(name)],
    )?;
    drive(&scenario.context, &mut scenario.root, Vec::new())?;
    assert_rename_is_queued_without_submit(&scenario, name)
}
fn assert_rename_is_queued_without_submit(scenario: &Scenario, name: &str) -> TestResult {
    assert!(matches!(scenario.log.drain().as_slice(),
        [super::super::super::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { id, name: queued })]
        if id == "g" && queued == name));
    assert_eq!(
        scenario.owner.borrow().view().groups.groups()[0].name,
        "Group"
    );
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}
fn rename_event(name: &str) -> egui::Event {
    if name.is_empty() {
        egui::Event::Key {
            key: egui::Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    } else {
        egui::Event::Text(name.into())
    }
}
