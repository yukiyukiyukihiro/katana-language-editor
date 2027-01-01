use super::*;

pub(super) fn assert_rejected_staged(log: &crate::WorkspaceEffectLog) {
    assert!(matches!(
        log.take(),
        Some(WorkspaceEffectOutcome::Rejected(
            WorkspaceRejection::StagedFrameClosed
        ))
    ));
}

pub(super) fn assert_frame_closed<T>(result: &Result<T, WorkspaceProjectionError>) {
    assert!(matches!(
        result,
        Err(WorkspaceProjectionError::StagedFrameClosed)
    ));
}
