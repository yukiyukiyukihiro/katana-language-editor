use super::super::notice_fixture::{NoticeCase, Snapshot};
use super::super::replacement::TestResult;
use crate::{
    WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider,
    WorkspaceProjectionError,
};
use std::rc::Rc;

#[test]
fn global_capture_mutably_borrowed_host_is_typed_without_io() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let before = Snapshot::capture(&case)?;
    let shared = case.host.shared();
    {
        let _held = shared.try_borrow_mut()?;
        assert!(matches!(
            provider.prepare_global_operation(WorkspaceGlobalOperation::Save),
            Err(WorkspaceProjectionError::HostBorrow)
        ));
    }
    assert!(!provider.prepared_activity());
    before.unchanged(&case)
}

#[test]
fn global_consume_owner_borrow_fault_keeps_document_and_real_file() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let effect = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    let before = Snapshot::capture(&case)?;
    {
        let _held = case.owner.try_borrow()?;
        assert!(effect.consume_once().is_err());
    }
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::OwnerBorrow
        ))
    ));
    before.unchanged(&case)
}

#[test]
fn global_consume_notice_borrow_fault_keeps_document_and_real_file() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let effect = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    let before = Snapshot::capture(&case)?;
    let errors = case.host.effect_error_slot();
    {
        let _held = errors.try_borrow()?;
        assert!(effect.consume_once().is_err());
    }
    assert!(matches!(
        case.log.take(),
        Some(WorkspaceEffectOutcome::Fault(
            WorkspaceProjectionError::HostBorrow
        ))
    ));
    before.unchanged(&case)
}
