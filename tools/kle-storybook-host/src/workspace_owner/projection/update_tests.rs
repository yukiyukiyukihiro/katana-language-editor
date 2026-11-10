#![cfg(test)]

use super::super::{WorkspaceLeaseProvider, WorkspaceProjectionError, WorkspaceTabOutcome};
use crate::GroupLifecycleAction as Action;
use crate::workspace_owner::tests::fixture::Fixture;
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

#[path = "update_tests/payload.rs"]
mod payload;

fn rename(name: &str) -> Action {
    Action::Rename {
        id: "g".into(),
        name: name.into(),
    }
}

#[test]
fn advance_applies_queued_action_once_and_records_original_operation() -> TestResult {
    let fixture = Fixture::new(None, false)?;
    let original = std::fs::read(&fixture.paths[0])?;
    let original_host = payload::original(&fixture)?;
    let settings = fixture.directory.path().join("settings.json");
    let settings_bytes = std::fs::read(&settings)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let log = provider.tab_effect_log()?;
    owner
        .borrow_mut()
        .queue_group_popup_action(rename("advanced"))?;
    assert_queued_without_effect(&owner, &settings, &settings_bytes, &log)?;

    assert!(provider.advance_workspace_update()?);
    assert_eq!(owner.borrow().pending_group_popup_action(), None);
    assert_eq!(owner.borrow().view().groups.groups()[0].name, "advanced");
    assert_success_outcome(log.drain())?;
    payload::assert_persisted(&owner, fixture.directory.path())?;
    assert_eq!(std::fs::read(&fixture.paths[0])?, original);
    payload::assert_original(&owner, &fixture.paths[0], &original_host)?;
    assert!(!provider.advance_workspace_update()?);
    assert!(provider.tab_effect_log()?.drain().is_empty());
    Ok(())
}

fn assert_queued_without_effect(
    owner: &Rc<RefCell<crate::WorkspaceAppOwner>>,
    settings: &std::path::Path,
    settings_bytes: &[u8],
    log: &crate::WorkspaceTabLog,
) -> TestResult {
    assert_eq!(owner.borrow().view().groups.groups()[0].name, "Group");
    assert_eq!(std::fs::read(settings)?, settings_bytes);
    assert!(log.drain().is_empty());
    Ok(())
}

fn assert_success_outcome(outcomes: Vec<WorkspaceTabOutcome>) -> TestResult {
    let [WorkspaceTabOutcome::Group(operation)] = outcomes.as_slice() else {
        return Err("expected one group outcome".into());
    };
    operation.binding_epoch?;
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::V2Write
            && matches!(&attempt.outcome, crate::SaveOutcome::Succeeded)
    }));
    Ok(())
}

#[test]
fn advance_empty_queue_returns_false_without_recording() -> TestResult {
    let fixture = Fixture::new(None, false)?;
    let path = fixture.directory.path().join("settings.json");
    let before = std::fs::read(&path)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let log = provider.tab_effect_log()?;
    assert!(!provider.advance_workspace_update()?);
    assert!(log.drain().is_empty());
    assert_eq!(owner.borrow().view().groups.groups()[0].name, "Group");
    assert_eq!(owner.borrow().pending_group_popup_action(), None);
    assert_eq!(std::fs::read(&path)?, before);
    Ok(())
}

#[test]
fn advance_owner_borrow_rejection_preserves_queue_and_log() -> TestResult {
    let fixture = Fixture::new(None, false)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let action = rename("after borrow");
    owner
        .borrow_mut()
        .queue_group_popup_action(action.clone())?;
    let log = provider.tab_effect_log()?;
    let borrowed = owner.borrow_mut();
    assert!(matches!(
        provider.advance_workspace_update(),
        Err(WorkspaceProjectionError::OwnerBorrow)
    ));
    assert_eq!(borrowed.pending_group_popup_action(), Some(&action));
    drop(borrowed);
    assert!(log.drain().is_empty());
    assert!(provider.advance_workspace_update()?);
    assert_eq!(owner.borrow().pending_group_popup_action(), None);
    assert!(matches!(
        log.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    Ok(())
}

#[test]
fn advance_failed_settings_save_consumes_action_without_retry() -> TestResult {
    let fixture = Fixture::new(None, false)?;
    let settings = fixture.directory.path().join("settings.json");
    std::fs::rename(&settings, fixture.directory.path().join("settings.backup"))?;
    std::fs::create_dir(&settings)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let log = provider.tab_effect_log()?;
    owner
        .borrow_mut()
        .queue_group_popup_action(Action::Ungroup { id: "g".into() })?;

    assert!(provider.advance_workspace_update()?);
    assert_eq!(owner.borrow().pending_group_popup_action(), None);
    assert_save_failure(log.drain())?;
    assert!(!provider.advance_workspace_update()?);
    assert!(provider.tab_effect_log()?.drain().is_empty());
    assert!(owner.borrow().view().groups.groups().is_empty());
    Ok(())
}

fn assert_save_failure(outcomes: Vec<WorkspaceTabOutcome>) -> TestResult {
    let [WorkspaceTabOutcome::Group(operation)] = outcomes.as_slice() else {
        return Err("expected one group outcome".into());
    };
    operation.binding_epoch?;
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::SettingsWrite
            && matches!(
                &attempt.outcome,
                crate::SaveOutcome::Failed(crate::SaveFailure::Io { .. })
            )
    }));
    Ok(())
}

#[test]
fn advance_keeps_queues_independent_between_owners() -> TestResult {
    let first = Fixture::new(None, false)?;
    let second = Fixture::new(None, false)?;
    let first_owner = Rc::new(RefCell::new(first.owner));
    let second_owner = Rc::new(RefCell::new(second.owner));
    let first_provider = WorkspaceLeaseProvider::new(Rc::clone(&first_owner));
    let second_provider = WorkspaceLeaseProvider::new(Rc::clone(&second_owner));
    first_owner
        .borrow_mut()
        .queue_group_popup_action(rename("first"))?;
    assert!(first_provider.advance_workspace_update()?);
    assert!(!second_provider.advance_workspace_update()?);
    assert_eq!(first_owner.borrow().view().groups.groups()[0].name, "first");
    assert_eq!(
        second_owner.borrow().view().groups.groups()[0].name,
        "Group"
    );
    assert!(matches!(
        first_provider.tab_effect_log()?.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    assert!(second_provider.tab_effect_log()?.drain().is_empty());
    Ok(())
}
