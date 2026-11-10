use super::super::{
    notice_fixture::NoticeCase,
    replacement::{TestResult, disk},
};
use crate::{
    WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider,
    WorkspaceProjectionError,
};
use std::{cell::RefCell, rc::Rc};

#[test]
fn global_operation_no_active_save_and_find_are_noops() -> TestResult {
    let fixture = crate::workspace_owner::tests::fixture::Fixture::new(None, false)?;
    let before = fixture.disk()?;
    let root = fixture.directory.path().to_owned();
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let revision = owner.borrow().projection.revision;
    for operation in operations() {
        assert!(provider.prepare_global_operation(operation)?.is_none());
    }
    assert_eq!(owner.borrow().view().raw_active_index, None);
    assert_eq!(owner.borrow().projection.revision, revision);
    assert!(!provider.prepared_activity());
    assert!(provider.effect_log()?.take().is_none());
    assert_eq!(disk(&root)?, before);
    Ok(())
}

#[test]
fn global_operation_unloaded_missing_host_is_typed_without_side_effects() -> TestResult {
    let fixture = crate::workspace_owner::tests::fixture::Fixture::new(Some(1), false)?;
    let before = fixture.disk()?;
    let root = fixture.directory.path().to_owned();
    let owner = Rc::new(RefCell::new(fixture.owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let revision = owner.borrow().projection.revision;
    for operation in operations() {
        assert!(matches!(
            provider.prepare_global_operation(operation),
            Err(WorkspaceProjectionError::MissingActiveHost)
        ));
    }
    assert_eq!(owner.borrow().view().raw_active_index, Some(1));
    assert_eq!(owner.borrow().projection.revision, revision);
    assert!(!provider.prepared_activity());
    assert!(provider.effect_log()?.take().is_none());
    assert_eq!(disk(&root)?, before);
    Ok(())
}

fn operations() -> [WorkspaceGlobalOperation; 2] {
    [
        WorkspaceGlobalOperation::Save,
        WorkspaceGlobalOperation::ToggleDocSearch,
    ]
}

#[test]
fn global_operation_replaced_binding_rejects_captured_save_without_changes() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let effect = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    let replacement = case.replace()?;
    let before_disk = super::super::replacement::disk(case.directory.path())?;
    let old_state = case.host.state();
    let new_state = replacement.state();
    let old_notice = case.host.last_effect_error();
    let new_notice = replacement.last_effect_error();
    super::super::notice_batches::consume(effect)?;
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            crate::WorkspaceRejection::BindingChanged
        ))
    ));
    assert!(case.log.take().is_none());
    assert_eq!(case.host.state(), old_state);
    assert_eq!(replacement.state(), new_state);
    assert_eq!(case.host.last_effect_error(), old_notice);
    assert_eq!(replacement.last_effect_error(), new_notice);
    assert_eq!(
        super::super::replacement::disk(case.directory.path())?,
        before_disk
    );
    Ok(())
}
