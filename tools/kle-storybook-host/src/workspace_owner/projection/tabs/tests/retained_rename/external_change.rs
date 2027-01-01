#![cfg(test)]

use super::fixture;
use super::{Scenario, TestResult, assert_group_name, normal_frame, replace_editor_text};

#[test]
fn external_group_change_or_deletion_rejects_pending_editor_input() -> TestResult {
    for delete_group in [false, true] {
        let case = fixture::case_with_setup(Some(0), false, |owner| {
            owner.request_inline_rename_group("g".into());
            Ok(())
        })?;
        let mut scenario = Scenario::from_case(case)?;
        super::phase_observation::normal_start(&mut scenario)?;
        replace_editor_text(&mut scenario, "stale input")?;
        assert_group_name(&scenario, "Group");

        apply_external_change(&mut scenario, delete_group)?;
        normal_frame(&mut scenario)?;
        assert_external_name(&scenario, delete_group)?;
        normal_frame(&mut scenario)?;
        assert_external_name(&scenario, delete_group)?;
        assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    }
    Ok(())
}

fn apply_external_change(scenario: &mut Scenario, delete_group: bool) -> TestResult {
    if delete_group {
        scenario.owner.borrow_mut().context.groups = crate::TextTabGroups::new(Vec::new());
    } else {
        let operation = scenario.owner.borrow_mut().apply_group_lifecycle(
            crate::GroupLifecycleAction::Rename {
                id: "g".into(),
                name: "external rename".into(),
            },
        )?;
        operation.binding_epoch?;
        assert!(!operation.outcome?.has_failed());
    }
    Ok(())
}

fn assert_external_name(scenario: &Scenario, delete_group: bool) -> TestResult {
    if delete_group {
        assert!(scenario.owner.borrow().view().groups.groups().is_empty());
    } else {
        assert_group_name(scenario, "external rename");
    }
    Ok(())
}
