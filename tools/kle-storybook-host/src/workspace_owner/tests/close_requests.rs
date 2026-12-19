use super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::text_document_registry::direct_selection::fixture::Records;
use crate::{
    GroupLifecycleAction, WorkspaceCloseOutcome, WorkspaceCloseRequest, WorkspaceCloseRequestError,
};
use std::fs;
mod confirmed;
mod raw_index;
type DocumentBytes = Vec<(std::path::PathBuf, Vec<u8>)>;

#[test]
fn confirmation_tracks_record_after_pin_reorders_documents() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let bytes = document_bytes(&f)?;
    let request = request_for(&mut f, 0)?;
    f.owner.toggle_pin(2)?.outcome.persistence?;
    assert_eq!(
        raw_paths(&f),
        vec![f.paths[2].clone(), f.paths[0].clone(), f.paths[1].clone()]
    );
    assert_eq!(f.owner.view().pending_close_confirm, Some(1));

    let result = f.owner.confirm_close_request(request)?;
    let report = result.outcome?;
    result.binding_epoch?;
    assert_eq!(
        report.outcome,
        WorkspaceCloseOutcome::Closed {
            path: Some(f.paths[0].clone())
        }
    );
    assert_eq!(f.owner.pending_close_request(), None);
    assert_eq!(document_bytes(&f)?, bytes);
    Ok(())
}

#[test]
fn cancel_clears_only_pending_request_without_filesystem_changes() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    let disk = f.disk()?;
    let bytes = document_bytes(&f)?;
    let (documents, active, groups, raw_active_index) = {
        let view = f.owner.view();
        (
            view.documents.clone(),
            view.active.clone(),
            (*view.groups).clone(),
            view.raw_active_index,
        )
    };

    let result = f.owner.cancel_close_request(request)?;
    assert_eq!(result.outcome, Ok(()));
    result.binding_epoch?;
    assert_eq!(f.owner.pending_close_request(), None);
    let after = f.owner.view();
    assert_eq!(after.documents, documents);
    assert_eq!(after.active, active);
    assert_eq!(after.groups, &groups);
    assert_eq!(after.raw_active_index, raw_active_index);
    assert_eq!(document_bytes(&f)?, bytes);
    assert_eq!(f.disk()?, disk);
    f.unchanged_hosts()
}

#[test]
fn superseded_request_is_rejected_without_mutation() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let old = request_for(&mut f, 0)?;
    let new = request_for(&mut f, 0)?;
    assert_ne!(old, new);
    let before = OwnerSnapshot::capture(&f)?;

    assert_request_error(
        f.owner.confirm_close_request(old)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    assert_request_error(
        f.owner.cancel_close_request(old)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    before.unchanged(&f)?;
    Ok(())
}

#[test]
fn duplicate_confirmation_is_rejected_without_further_mutation() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    assert!(f.owner.confirm_close_request(request)?.outcome.is_ok());
    let after_first = OwnerSnapshot::capture(&f)?;

    assert_request_error(
        f.owner.confirm_close_request(request)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    after_first.unchanged(&f)
}

#[test]
fn another_owners_request_cannot_confirm_or_cancel_local_request() -> TestResult {
    let mut local = Fixture::new(Some(0), true)?;
    let mut foreign = Fixture::new(Some(0), true)?;
    let local_request = request_for(&mut local, 0)?;
    let foreign_request = request_for(&mut foreign, 0)?;
    let before = OwnerSnapshot::capture(&local)?;

    assert_ne!(local_request, foreign_request);
    assert_request_error(
        local.owner.confirm_close_request(foreign_request)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    assert_request_error(
        local.owner.cancel_close_request(foreign_request)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    before.unchanged(&local)
}

#[test]
fn group_close_then_same_path_reopen_rejects_old_request() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    let old_record = record_identity(&f, &f.paths[0])?;
    f.owner
        .apply_group_lifecycle(GroupLifecycleAction::Close { id: "g".into() })?
        .outcome?;
    assert_eq!(f.owner.pending_close_request(), Some(request));
    f.foreground(0)?;
    let new_record = record_identity(&f, &f.paths[0])?;
    assert_ne!(old_record, new_record);
    let before = OwnerSnapshot::capture(&f)?;

    assert_request_error(
        f.owner.confirm_close_request(request)?,
        WorkspaceCloseRequestError::MissingDocument,
    )?;
    before.unchanged(&f)
}

#[test]
fn removed_document_without_reopen_reports_missing_document() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    f.owner
        .apply_group_lifecycle(GroupLifecycleAction::Close { id: "g".into() })?
        .outcome?;
    let before = OwnerSnapshot::capture(&f)?;

    assert_request_error(
        f.owner.cancel_close_request(request)?,
        WorkspaceCloseRequestError::MissingDocument,
    )?;
    before.unchanged(&f)
}

fn request_for(f: &mut Fixture, index: usize) -> TestResult<WorkspaceCloseRequest> {
    f.owner.request_close_document(index)?;
    f.owner
        .pending_close_request()
        .ok_or_else(|| "close request not recorded".into())
}

fn assert_request_error<T>(
    operation: crate::WorkspaceOperation<Result<T, WorkspaceCloseRequestError>>,
    expected: WorkspaceCloseRequestError,
) -> TestResult {
    assert!(matches!(operation.outcome, Err(actual) if actual == expected));
    operation.binding_epoch?;
    Ok(())
}

fn raw_paths(f: &Fixture) -> Vec<std::path::PathBuf> {
    Records::capture(f.owner.coordinator.registry_for_owner())
        .slots
        .into_iter()
        .map(|slot| slot.path)
        .collect()
}

fn record_identity(f: &Fixture, path: &std::path::Path) -> TestResult<uuid::Uuid> {
    let count = f.owner.view().documents.len();
    let registry = f.owner.coordinator.registry_for_owner();
    (0..count)
        .find_map(|index| {
            registry
                .owner_tab_record(index)
                .filter(|(_, candidate, _)| *candidate == path)
                .map(|(identity, _, _)| identity)
        })
        .ok_or_else(|| "document record not found by path".into())
}
fn document_bytes(f: &Fixture) -> TestResult<DocumentBytes> {
    f.paths
        .iter()
        .filter(|path| path.exists())
        .map(|path| Ok((path.clone(), fs::read(path)?)))
        .collect()
}
