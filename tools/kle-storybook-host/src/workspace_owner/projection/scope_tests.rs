use super::WorkspaceEffectScope;
use crate::workspace_owner::projection::{
    WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceProjectionError,
};
use crate::{ClipboardError, HostError, StorageError};

#[test]
fn d2_all_handled_io_errors_stay_operation_rejections_not_applied() {
    for error in [
        HostError::Storage(StorageError::Unconfigured),
        HostError::Clipboard(ClipboardError::Unconfigured),
        HostError::MixedExternalWrites,
    ] {
        assert!(matches!(
            WorkspaceEffectScope::classify(Err(error)),
            WorkspaceEffectOutcome::OperationRejected(_)
        ));
    }
}

#[test]
fn d2_unexpected_host_protocol_error_stays_fault() {
    assert!(matches!(
        WorkspaceEffectScope::classify(Err(HostError::MissingFinalSelection)),
        WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::Host(
            HostError::MissingFinalSelection
        ))
    ));
}

#[test]
fn d2_later_frame_applied_does_not_erase_prior_io_rejection() {
    let log = WorkspaceEffectLog::default();
    log.record(WorkspaceEffectOutcome::OperationRejected(
        HostError::MixedExternalWrites,
    ));
    log.record(WorkspaceEffectOutcome::Applied);
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::OperationRejected(
            HostError::MixedExternalWrites
        ))
    ));
    assert!(matches!(log.take(), Some(WorkspaceEffectOutcome::Applied)));
    assert!(log.take().is_none());
}
#[path = "scope_tests/global_operation_tests.rs"]
mod global_operation_tests;
#[path = "scope_tests/notice_batches.rs"]
mod notice_batches;
#[path = "scope_tests/notice_fixture.rs"]
mod notice_fixture;
#[path = "scope_tests/notice_guard_tests.rs"]
mod notice_guard_tests;
#[path = "scope_tests/notice_tests.rs"]
mod notice_tests;
#[path = "scope/recovery_tests.rs"]
mod recovery_tests;
#[path = "scope_tests/replacement.rs"]
mod replacement;
#[path = "scope_tests/replacement_tests.rs"]
mod replacement_tests;
