use super::{Fixture, GroupLifecycleAction, OwnerSnapshot, TestResult, WorkspaceCloseRequestError};
use super::{assert_request_error, request_for};
use crate::WorkspaceBulkClose;

fn indices(f: &Fixture, raw: Option<usize>, current: Option<usize>) {
    let view = f.owner.view();
    assert_eq!(view.pending_close_raw_index, raw);
    assert_eq!(view.pending_close_confirm, current);
}

#[test]
fn reorder_and_removing_preceding_record_preserve_issued_index() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    f.owner.toggle_pin(2)?.outcome.persistence?;
    indices(&f, Some(0), Some(1));
    f.owner.toggle_pin(0)?.outcome.persistence?;
    f.owner.request_close_document(0)?.binding_epoch?;
    indices(&f, Some(0), Some(0));
    let report = f.owner.confirm_close_request(request)?;
    assert!(
        matches!(report.outcome?.outcome, crate::WorkspaceCloseOutcome::Closed { path: Some(path) } if path == f.paths[0])
    );
    report.binding_epoch?;
    indices(&f, None, None);
    Ok(())
}

#[test]
fn removed_and_recreated_target_remain_missing() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let request = request_for(&mut f, 0)?;
    f.owner
        .apply_group_lifecycle(GroupLifecycleAction::Close { id: "g".into() })?
        .outcome?;
    indices(&f, Some(0), None);
    let before = OwnerSnapshot::capture(&f)?;
    assert_request_error(
        f.owner.cancel_close_request(request)?,
        WorkspaceCloseRequestError::MissingDocument,
    )?;
    before.unchanged(&f)?;
    f.foreground(0)?;
    indices(&f, Some(0), None);
    let before = OwnerSnapshot::capture(&f)?;
    assert_request_error(
        f.owner.confirm_close_request(request)?,
        WorkspaceCloseRequestError::MissingDocument,
    )?;
    before.unchanged(&f)
}

#[test]
fn new_request_force_and_bulk_keep_distinct_semantics() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    let old = request_for(&mut f, 0)?;
    f.owner.toggle_pin(2)?.outcome.persistence?;
    let new = request_for(&mut f, 1)?;
    assert_ne!(old, new);
    indices(&f, Some(1), Some(1));
    let before = OwnerSnapshot::capture(&f)?;
    assert_request_error(
        f.owner.confirm_close_request(old)?,
        WorkspaceCloseRequestError::RequestMismatch,
    )?;
    before.unchanged(&f)?;
    f.owner
        .close_documents_bulk(WorkspaceBulkClose::All)?
        .binding_epoch?;
    indices(&f, Some(1), None);
    let before = OwnerSnapshot::capture(&f)?;
    assert_request_error(
        f.owner.confirm_close_request(new)?,
        WorkspaceCloseRequestError::MissingDocument,
    )?;
    before.unchanged(&f)?;
    f.owner.force_close_document(0)?.binding_epoch?;
    indices(&f, None, None);
    Ok(())
}
