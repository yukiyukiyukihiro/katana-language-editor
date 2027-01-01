use super::{AppCase, FOREIGN, TestResult};
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::{
    ActiveDocumentView, DocumentState, HostError, StorageError, WorkspaceEffectOutcome,
};

impl AppCase {
    pub(super) fn active_state(&self) -> TestResult<DocumentState> {
        let owner = self
            .host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .try_borrow()?;
        let ActiveDocumentView::Text { path, state } = owner.view().active else {
            return Err("real active text missing".into());
        };
        assert_eq!(path, std::fs::canonicalize(self.document())?);
        Ok(state)
    }
}

pub(super) fn latest_rejection(case: &AppCase) -> TestResult<*const HostError> {
    Ok(std::ptr::from_ref(rejection(case)?))
}

fn rejection(case: &AppCase) -> TestResult<&HostError> {
    let latest = case
        .host
        .diagnostics
        .latest_failure()
        .ok_or("latest rejection missing")?;
    assert_eq!(latest.disposition, Disposition::KnownFailure);
    let DiagnosticRecord::Effect {
        outcome: WorkspaceEffectOutcome::OperationRejected(error),
        ..
    } = &latest.record
    else {
        return Err("latest is not original typed Save rejection".into());
    };
    Ok(error)
}

pub(super) fn assert_storage_rejection(
    case: &AppCase,
    edited: &DocumentState,
) -> TestResult<String> {
    let path = std::fs::canonicalize(case.document())?;
    let expected = HostError::Storage(StorageError::ExternalChange { path: path.clone() });
    let HostError::Storage(StorageError::ExternalChange { path: actual }) = rejection(case)? else {
        return Err("real Save external-change cause missing".into());
    };
    assert_eq!(actual, &path);
    assert!(case.host.diagnostics.ensure_active().is_ok());
    assert_eq!(case.host.diagnostics.pending_len(), 0);
    assert_eq!(case.active_state()?, *edited);
    assert_eq!(std::fs::read_to_string(case.document())?, FOREIGN);
    Ok(expected.to_string())
}

pub(super) fn assert_saved(
    case: &AppCase,
    edited: &DocumentState,
    rejected: *const HostError,
) -> TestResult {
    let state = case.active_state()?;
    assert_eq!(state.text, edited.text);
    assert!(!state.dirty);
    assert_eq!(std::fs::read_to_string(case.document())?, edited.text);
    assert_eq!(latest_rejection(case)?, rejected);
    assert_eq!(case.host.diagnostics.pending_len(), 0);
    assert!(case.host.diagnostics.ensure_active().is_ok());
    Ok(())
}
