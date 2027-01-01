#![cfg(test)]

use super::fixture;
use super::{
    Scenario, TestResult, assert_editor, assert_editor_id, assert_group_name, editor_focus_id,
    normal_frame, normal_frame_with_events, replace_editor_text,
};

#[test]
fn retained_editor_applies_continuous_unicode_and_empty_changes_on_next_provider_pass() -> TestResult
{
    let mut scenario = requested_scenario()?;
    let editor = open_requested_editor(&mut scenario)?;
    replace_editor_text(&mut scenario, "日本語")?;
    assert_next_apply(&mut scenario, "Group", "日本語")?;
    apply_rename(&mut scenario, "⭐", "日本語", "日本語⭐")?;
    apply_rename(&mut scenario, "️", "日本語⭐", "日本語⭐️")?;
    apply_empty_rename(&mut scenario)?;
    assert_rename_event_order(&mut scenario);
    let empty_frame = normal_frame(&mut scenario)?;
    assert_editor_id(&empty_frame, "", editor)?;
    apply_rename(&mut scenario, "追加入力", "", "追加入力")?;
    let resumed_frame = normal_frame(&mut scenario)?;
    assert_editor_id(&resumed_frame, "追加入力", editor)?;
    assert_resumed_event_order(&mut scenario);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert_persisted_group_name(&scenario, "追加入力")?;
    assert_restarted_group(scenario)?;
    Ok(())
}

fn assert_persisted_group_name(scenario: &Scenario, name: &str) -> TestResult {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let state_path = scenario
        .owner
        .borrow()
        .context
        .store
        .workspace_state_path(root)?;
    let state: serde_json::Value = serde_json::from_slice(&std::fs::read(state_path)?)?;
    assert_eq!(state["groups"][0]["name"], name);
    Ok(())
}

fn requested_scenario() -> TestResult<Scenario> {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.request_inline_rename_group("g".into());
        Ok(())
    })?;
    Scenario::from_case(case)
}

fn open_requested_editor(scenario: &mut Scenario) -> TestResult<u64> {
    let opened = super::phase_observation::normal_start(scenario)?;
    assert_editor(&opened, "Group", true)?;
    assert_eq!(scenario.owner.borrow().pending_inline_rename_group(), None);
    editor_focus_id(&opened)
}

fn apply_rename(scenario: &mut Scenario, text: &str, old_name: &str, new_name: &str) -> TestResult {
    normal_frame_with_text(scenario, text)?;
    assert_group_name(scenario, old_name);
    assert_next_apply(scenario, old_name, new_name)
}

fn apply_empty_rename(scenario: &mut Scenario) -> TestResult {
    replace_editor_text(scenario, "")?;
    assert_group_name(scenario, "日本語⭐️");
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert_next_apply(scenario, "日本語⭐️", "")?;
    assert_persisted_group_name(scenario, "")?;
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn assert_restarted_group(scenario: Scenario) -> TestResult {
    let expected = scenario.owner.borrow().view().groups.groups().to_vec();
    let Scenario {
        _directory: directory,
        path,
        bytes,
        owner,
        provider,
        root: editor,
        ..
    } = scenario;
    drop((editor, provider, owner));
    let root = path.parent().ok_or("fixture root missing")?;
    let restarted = super::super::restart::restore_from_saved_session(root)?;
    assert_eq!(restarted.owner.view().groups.groups(), expected);
    assert_eq!(std::fs::read(path)?, bytes);
    drop(directory);
    Ok(())
}

fn assert_next_apply(scenario: &mut Scenario, old_name: &str, new_name: &str) -> TestResult {
    normal_frame(scenario)?;
    assert_group_name(scenario, old_name);
    normal_frame(scenario)?;
    assert_group_name(scenario, new_name);
    Ok(())
}

fn assert_rename_event_order(scenario: &mut Scenario) {
    assert!(matches!(scenario.log.drain().as_slice(), [
        crate::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { name, .. }),
        crate::WorkspaceTabOutcome::Group(crate::WorkspaceOperation { binding_epoch: Ok(0), outcome: Ok(_), .. }),
        crate::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { name: star, .. }),
        crate::WorkspaceTabOutcome::Group(crate::WorkspaceOperation { binding_epoch: Ok(0), outcome: Ok(_), .. }),
        crate::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { name: selector, .. }),
        crate::WorkspaceTabOutcome::Group(crate::WorkspaceOperation { binding_epoch: Ok(0), outcome: Ok(_), .. }),
        crate::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { name: empty, .. }),
        crate::WorkspaceTabOutcome::Group(crate::WorkspaceOperation { binding_epoch: Ok(0), outcome: Ok(_), .. }),
    ] if name == "日本語" && star == "日本語⭐" && selector == "日本語⭐️" && empty.is_empty()));
}

fn assert_resumed_event_order(scenario: &mut Scenario) {
    assert!(matches!(scenario.log.drain().as_slice(), [
        crate::WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Rename { name, .. }),
        crate::WorkspaceTabOutcome::Group(crate::WorkspaceOperation { binding_epoch: Ok(0), outcome: Ok(_), .. }),
    ] if name == "追加入力"));
}

fn normal_frame_with_text(scenario: &mut Scenario, text: &str) -> TestResult {
    normal_frame_with_events(scenario, vec![egui::Event::Text(text.into())])?;
    Ok(())
}
