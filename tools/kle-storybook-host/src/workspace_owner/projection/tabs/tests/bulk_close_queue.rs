use super::fixture::record_identity;
use super::*;
use crate::WorkspaceBulkClose as Bulk;

mod competition;
mod failure;
mod lifetime;

fn operation(case: &Case, action: Bulk) -> TabStripProposalOperation {
    match action {
        Bulk::All => TabStripProposalOperation::CloseAll,
        Bulk::Others(index) => TabStripProposalOperation::CloseOthers(case.tabs[index].clone()),
        Bulk::Left(index) => TabStripProposalOperation::CloseToLeft(case.tabs[index].clone()),
        Bulk::Right(index) => TabStripProposalOperation::CloseToRight(case.tabs[index].clone()),
    }
}

fn anchor(case: &Case, action: Bulk) -> TestResult<Option<uuid::Uuid>> {
    match action {
        Bulk::All => Ok(None),
        Bulk::Others(index) | Bulk::Left(index) | Bulk::Right(index) => {
            record_identity(case, index).map(Some)
        }
    }
}

pub(super) fn queue_and_apply(case: &mut Case, action: Bulk) -> TestResult {
    let mut before = case.snapshot()?;
    before.pending_tab_bulk_close = Some((action, anchor(case, action)?));
    case.accepted(1, operation(case, action))?;
    assertions::assert_unchanged(case, &before)?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::BulkCloseQueued(queued)] if *queued == action));
    case.advance_workspace_update()
}

#[test]
fn all_bulk_kinds_defer_effects_and_preserve_raw_order_history_and_active_fallback() -> TestResult {
    for (action, kept, closed) in [
        (Bulk::All, vec![], vec![0, 1, 2]),
        (Bulk::Others(0), vec![0], vec![1, 2]),
        (Bulk::Left(2), vec![2], vec![0, 1]),
        (Bulk::Right(0), vec![0], vec![1, 2]),
    ] {
        let mut case = Case::new(Some(1), false)?;
        let before = case.snapshot()?;
        queue_and_apply(&mut case, action)?;
        assert_bulk_report(&case, action)?;
        assert_bulk_state(&case, &before, &kept, &closed)?;
    }
    Ok(())
}

fn assert_bulk_state(
    case: &Case,
    before: &Snapshot,
    kept: &[usize],
    closed: &[usize],
) -> TestResult {
    let after = case.snapshot()?;
    assert_closed_layout(case, &after, kept, closed);
    assert_eq!(
        &after.files[..case.files.len()],
        &before.files[..case.files.len()]
    );
    let groups = if kept.contains(&0) {
        before.groups.clone()
    } else {
        vec![]
    };
    assert_eq!(after.groups, groups);
    assert_eq!(after.pending_tab_bulk_close, None);
    assert_no_second_apply(case, &after)
}

fn assert_closed_layout(case: &Case, after: &Snapshot, kept: &[usize], closed: &[usize]) {
    let paths = kept
        .iter()
        .map(|&index| case.files[index].clone())
        .collect::<Vec<_>>();
    let history = closed
        .iter()
        .map(|&index| (case.files[index].clone(), false))
        .collect::<Vec<_>>();
    assert_eq!(
        after
            .documents
            .iter()
            .map(|doc| doc.path.clone())
            .collect::<Vec<_>>(),
        paths
    );
    assert_eq!(after.recently_closed, history);
    assert_eq!(
        after.raw_active,
        if kept.is_empty() { None } else { Some(0) }
    );
}

fn assert_bulk_report(case: &Case, action: Bulk) -> TestResult {
    let records = case.log.drain();
    let [WorkspaceTabOutcome::Close(operation)] = records.as_slice() else {
        return Err("bulk close report missing".into());
    };
    operation.binding_epoch?;
    assert_bulk_result(&operation.outcome, action)
}

fn assert_bulk_result(report: &crate::WorkspaceCloseReport, action: Bulk) -> TestResult {
    assert_eq!(report.outcome, crate::WorkspaceCloseOutcome::BulkProcessed);
    let save = report
        .persistence
        .as_ref()
        .ok_or("bulk save missing")?
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!save.has_failed());
    assert!(!save.attempts.is_empty());
    let expected = if matches!(action, Bulk::Others(_)) {
        vec![]
    } else {
        vec![crate::WorkspaceOwnerUnavailable::ClosedTabPreviews]
    };
    assert_eq!(report.unavailable, expected);
    Ok(())
}

fn assert_no_second_apply(case: &Case, after: &Snapshot) -> TestResult {
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(case, after)
}

#[test]
fn bulk_all_keeps_pinned_records_and_bypasses_dirty_confirmation() -> TestResult {
    let mut case = fixture::case_with_setup(Some(0), true, |owner| {
        owner.toggle_pin(2)?.binding_epoch?;
        Ok(())
    })?;
    queue_and_apply(&mut case, Bulk::All)?;
    assert_bulk_report(&case, Bulk::All)?;
    let after = case.snapshot()?;
    assert_eq!(after.documents.len(), 1);
    assert_eq!(after.documents[0].path, case.files[2]);
    assert!(after.documents[0].pinned);
    assert_eq!(after.pending_close_request, None);
    assert_eq!(after.pending_close_confirm, None);
    assert_eq!(after.raw_active, Some(0));
    assert_no_second_apply(&case, &after)
}
