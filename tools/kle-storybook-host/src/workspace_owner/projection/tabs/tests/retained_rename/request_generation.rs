#![cfg(test)]

use super::{Scenario, TestResult, assert_editor, fixture, normal_frame};

#[test]
fn old_start_receipt_does_not_clear_new_request_for_the_same_group() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.request_inline_rename_group("g".into());
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    super::phase_observation::enabled_start(&mut scenario)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    scenario
        .owner
        .borrow_mut()
        .request_inline_rename_group("g".into());

    assert_old_ack_does_not_clear_rearmed_request(&mut scenario)?;
    let rearmed = open_rearmed_editor(&mut scenario)?;
    assert_editor(&rearmed, "Group", true)?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn assert_old_ack_does_not_clear_rearmed_request(scenario: &mut Scenario) -> TestResult {
    normal_frame(scenario)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn open_rearmed_editor(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let enabled = normal_frame(scenario)?;
    assert_editor(&enabled, "Group", true)?;
    assert_eq!(
        scenario.owner.borrow().pending_inline_rename_group(),
        Some("g")
    );
    normal_frame(scenario)
}
