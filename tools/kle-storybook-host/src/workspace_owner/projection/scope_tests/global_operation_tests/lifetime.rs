use super::super::{
    notice_fixture::NoticeCase,
    replacement::{TestResult, disk},
};
use crate::{
    WorkspaceEffectOutcome, WorkspaceGlobalOperation, WorkspaceLeaseProvider, WorkspaceRejection,
};
use std::rc::Rc;

#[test]
fn global_operation_dropped_owner_rejects_captured_save_without_io() -> TestResult {
    let case = NoticeCase::dirty()?;
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let effect = provider
        .prepare_global_operation(WorkspaceGlobalOperation::Save)?
        .ok_or("Save effect missing")?;
    let NoticeCase {
        owner,
        host,
        log,
        directory,
    } = case;
    let before_state = host.state();
    let before_notice = host.last_effect_error();
    let before_disk = disk(directory.path())?;
    drop(provider);
    drop(owner);
    super::super::notice_batches::consume(effect)?;
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::OwnerDropped
        ))
    ));
    assert!(log.take().is_none());
    assert_eq!(host.state(), before_state);
    assert_eq!(host.last_effect_error(), before_notice);
    assert_eq!(disk(directory.path())?, before_disk);
    Ok(())
}
